use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Bytes, Env};
use soroban_zk_sentinel_checks::pool::*;
use soroban_zk_sentinel_checks::{
    Outcome, PoolAbi, PoolCheckConfig, PoolTarget, ProofFactory, ProvedNote, Recipient,
    SorobanPoolTarget, Withdrawal, run_pool_checks,
};
use soroban_zk_sentinel_core::adapter::{
    AdapterError, ElementKind, MutationKind, ProofAdapter, ProofElement,
};
use soroban_zk_sentinel_core::rng::SplitMix64;
use soroban_zk_sentinel_core::{Backend, CheckStatus, Error, FindingClass, Result, Severity};
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;
use soroban_zk_sentinel_reference::{
    FR_MODULUS_BE, Pool, Verifier, VerifierClient, recipient_to_scalar,
};

#[derive(Default, Clone, Copy)]
struct Flaws {
    allow_reuse: bool,
    alias_ok: bool,
    accept_unknown_root: bool,
    unbounded_roots: bool,
    ignore_recipient: bool,
    ignore_amount: bool,
    burn_on_failure: bool,
    dedupe_by_proof: bool,
    ignore_verification: bool,
    allow_nonpositive: bool,
    reject_all: bool,
    hook: Hook,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Hook {
    #[default]
    None,
    Atomic,
    NonAtomic,
}

#[derive(Default)]
struct State {
    roots: Vec<Vec<u8>>,
    spent: HashSet<Vec<u8>>,
    balances: HashMap<u32, i128>,
}

struct FakePool {
    flaws: Flaws,
    state: RefCell<State>,
}

fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |a, b| a ^ b)
}

fn encode(root: &[u8], nullifier: &[u8], recipient: &[u8; 32], amount: i128) -> Vec<u8> {
    let mut proof = Vec::with_capacity(256);
    proof.extend_from_slice(root);
    proof.extend_from_slice(nullifier);
    proof.extend_from_slice(recipient);
    proof.extend_from_slice(&(amount as u128).to_be_bytes());
    proof.resize(255, 0);
    proof.push(checksum(&proof));
    proof
}

type Decoded = (Vec<u8>, Vec<u8>, Vec<u8>, i128);

fn decode(proof: &[u8]) -> Option<Decoded> {
    if proof.len() != 256 || checksum(&proof[..255]) != proof[255] {
        return None;
    }
    let amount = u128::from_be_bytes(proof[96..112].try_into().ok()?) as i128;
    Some((
        proof[..32].to_vec(),
        proof[32..64].to_vec(),
        proof[64..96].to_vec(),
        amount,
    ))
}

fn scalar_of(index: u32) -> [u8; 32] {
    let mut s = [0u8; 32];
    s[28..].copy_from_slice(&(index + 1).to_be_bytes());
    s
}

fn reduce(value: &[u8]) -> Vec<u8> {
    if value.len() == 32 && value >= FR_MODULUS_BE.as_slice() {
        let mut out = value.to_vec();
        let mut borrow = 0i16;
        for i in (0..32).rev() {
            let mut d = out[i] as i16 - FR_MODULUS_BE[i] as i16 - borrow;
            borrow = if d < 0 {
                d += 256;
                1
            } else {
                0
            };
            out[i] = d as u8;
        }
        out
    } else {
        value.to_vec()
    }
}

impl FakePool {
    fn boxed(flaws: Flaws) -> Box<dyn PoolTarget> {
        Box::new(FakePool {
            flaws,
            state: RefCell::new(State::default()),
        })
    }

    fn attempt(&self, w: &Withdrawal, fail_payout: bool) -> Outcome {
        let f = self.flaws;
        if f.reject_all {
            return Outcome::RejectedFalse;
        }
        let key = if f.dedupe_by_proof {
            w.proof.clone()
        } else {
            w.nullifier.clone()
        };
        let mut st = self.state.borrow_mut();
        if f.burn_on_failure {
            st.spent.insert(w.nullifier.clone());
        }
        if !f.accept_unknown_root && !st.roots.contains(&w.root) {
            return Outcome::ContractError(1);
        }
        if !f.alias_ok && w.nullifier.as_slice() >= FR_MODULUS_BE.as_slice() {
            return Outcome::ContractError(3);
        }
        if !f.allow_reuse && st.spent.contains(&key) && !f.burn_on_failure {
            return Outcome::ContractError(2);
        }
        if w.amount <= 0 && !f.allow_nonpositive {
            return Outcome::ContractError(5);
        }
        let decoded = decode(&w.proof);
        let Some((root, nullifier, rscalar, amount)) = decoded.or_else(|| {
            f.ignore_verification.then(|| {
                (
                    w.root.clone(),
                    reduce(&w.nullifier),
                    scalar_of(w.recipient).to_vec(),
                    w.amount,
                )
            })
        }) else {
            return Outcome::RejectedFalse;
        };
        let reduced = reduce(&w.nullifier);
        let ok = root == w.root
            && nullifier == reduced
            && (f.ignore_recipient || rscalar == scalar_of(w.recipient).to_vec())
            && (f.ignore_amount || amount == w.amount);
        if !ok {
            return Outcome::RejectedFalse;
        }
        if fail_payout {
            st.spent.insert(key.clone());
            return Outcome::ContractError(9);
        }
        st.spent.insert(key);
        *st.balances.entry(w.recipient).or_insert(0) += w.amount;
        Outcome::Accepted
    }
}

impl PoolTarget for FakePool {
    fn recipient(&self, index: u32) -> Recipient {
        Recipient {
            id: index,
            scalar: scalar_of(index),
        }
    }
    fn deposit_root(&self, root: &[u8]) -> Outcome {
        let mut st = self.state.borrow_mut();
        st.roots.push(root.to_vec());
        if !self.flaws.unbounded_roots && st.roots.len() > 8 {
            st.roots.remove(0);
        }
        Outcome::Accepted
    }
    fn withdraw(&self, w: &Withdrawal) -> Outcome {
        if self.flaws.burn_on_failure && self.state.borrow().spent.contains(&w.nullifier) {
            return Outcome::ContractError(2);
        }
        self.attempt(w, false)
    }
    fn is_spent(&self, n: &[u8]) -> Option<bool> {
        Some(self.state.borrow().spent.contains(n))
    }
    fn balance(&self, r: u32) -> Option<i128> {
        Some(*self.state.borrow().balances.get(&r).unwrap_or(&0))
    }
    fn withdraw_with_payout_failure(&self, w: &Withdrawal) -> Option<Outcome> {
        match self.flaws.hook {
            Hook::None => None,
            Hook::Atomic => Some(Outcome::ContractError(9)),
            Hook::NonAtomic => Some(self.attempt(w, true)),
        }
    }
}

struct FakeFactory;

impl ProofFactory for FakeFactory {
    fn prove(&self, note: u64, recipient: &Recipient, amount: i128) -> Result<ProvedNote> {
        let mut root = vec![0u8; 32];
        root[24..].copy_from_slice(&(note * 3 + 1).to_be_bytes());
        let mut nullifier = vec![0u8; 32];
        nullifier[24..].copy_from_slice(&(note * 5 + 2).to_be_bytes());
        Ok(ProvedNote {
            proof: encode(&root, &nullifier, &recipient.scalar, amount),
            root,
            nullifier,
        })
    }
}

fn run(flaws: Flaws, config: PoolCheckConfig) -> soroban_zk_sentinel_checks::CampaignOutput {
    let make = move || FakePool::boxed(flaws);
    run_pool_checks(&Groth16Bn254Adapter, &make, &FakeFactory, &config).unwrap()
}

fn rules(out: &soroban_zk_sentinel_checks::CampaignOutput) -> Vec<&str> {
    out.findings.iter().map(|f| f.rule_id.as_str()).collect()
}

fn status(out: &soroban_zk_sentinel_checks::CampaignOutput, id: &str) -> CheckStatus {
    out.checks.iter().find(|c| c.check_id == id).unwrap().status
}

#[test]
fn a_correct_pool_produces_no_findings_and_records_unsupported_checks() {
    let out = run(Flaws::default(), PoolCheckConfig::new(1));
    assert!(out.findings.is_empty(), "{:?}", rules(&out));
    for id in [
        CHECK_NULLIFIER_SINGLE_USE,
        CHECK_NULLIFIER_ALIAS,
        CHECK_UNKNOWN_ROOT,
        CHECK_STALE_ROOT,
        CHECK_RECIPIENT_BINDING,
        CHECK_AMOUNT_BINDING,
        CHECK_FAILED_ATOMICITY,
    ] {
        assert_eq!(status(&out, id), CheckStatus::Executed, "{id}");
    }
    assert_eq!(
        status(&out, CHECK_CHAIN_CONTRACT_BINDING),
        CheckStatus::Unsupported
    );
    assert_eq!(
        status(&out, CHECK_FORCED_PAYOUT_FAILURE),
        CheckStatus::Unsupported
    );
}

#[test]
fn nullifier_reuse_is_detected() {
    let out = run(
        Flaws {
            allow_reuse: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert_eq!(rules(&out), vec![RULE_NULLIFIER_REUSE]);
    assert_eq!(out.findings[0].severity, Severity::Critical);
    assert_eq!(
        out.findings[0].class,
        FindingClass::ConfirmedRuntimeViolation
    );
}

#[test]
fn non_canonical_nullifier_aliases_are_detected() {
    let out = run(
        Flaws {
            alias_ok: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert_eq!(rules(&out), vec![RULE_NULLIFIER_ALIAS]);
    assert!(out.findings[0].requirements.contains(&"FR-12".to_owned()));
}

#[test]
fn unknown_roots_are_detected() {
    let out = run(
        Flaws {
            accept_unknown_root: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert!(rules(&out).contains(&RULE_ROOT_UNKNOWN));
}

#[test]
fn stale_roots_are_a_violation_when_a_limit_is_declared_and_a_heuristic_otherwise() {
    let flaws = Flaws {
        unbounded_roots: true,
        ..Flaws::default()
    };
    let mut declared = PoolCheckConfig::new(1);
    declared.root_history_limit = Some(8);
    assert_eq!(rules(&run(flaws, declared)), vec![RULE_ROOT_STALE]);
    let undeclared = run(flaws, PoolCheckConfig::new(1));
    assert_eq!(rules(&undeclared), vec![RULE_ROOT_UNBOUNDED]);
    assert_eq!(
        undeclared.findings[0].class,
        FindingClass::HeuristicSuspicion
    );
    let mut bounded = PoolCheckConfig::new(1);
    bounded.root_history_limit = Some(8);
    assert!(run(Flaws::default(), bounded).findings.is_empty());
}

#[test]
fn unbound_recipient_and_amount_are_detected_independently() {
    let r = run(
        Flaws {
            ignore_recipient: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert_eq!(rules(&r), vec![RULE_UNBOUND_RECIPIENT]);
    let a = run(
        Flaws {
            ignore_amount: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert_eq!(rules(&a), vec![RULE_UNBOUND_AMOUNT]);
}

#[test]
fn state_changes_from_failed_withdrawals_are_detected() {
    let out = run(
        Flaws {
            burn_on_failure: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert!(
        rules(&out).contains(&RULE_NULLIFIER_BURNED),
        "{:?}",
        rules(&out)
    );
}

#[test]
fn forced_payout_failure_runs_only_when_the_target_offers_the_hook() {
    let atomic = run(
        Flaws {
            hook: Hook::Atomic,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert!(atomic.findings.is_empty());
    assert_eq!(
        status(&atomic, CHECK_FORCED_PAYOUT_FAILURE),
        CheckStatus::Executed
    );
    let broken = run(
        Flaws {
            hook: Hook::NonAtomic,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert_eq!(rules(&broken), vec![RULE_NULLIFIER_BURNED]);
}

#[test]
fn a_pool_that_rejects_everything_only_yields_the_baseline_finding() {
    let out = run(
        Flaws {
            reject_all: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert_eq!(rules(&out), vec![RULE_POOL_BASELINE_REJECTED]);
    let skipped = out
        .checks
        .iter()
        .filter(|c| c.status == CheckStatus::Skipped)
        .count();
    assert_eq!(skipped, 9);
}

struct NoModulus;

impl ProofAdapter for NoModulus {
    fn backend(&self) -> Backend {
        Backend::Groth16Bn254
    }
    fn proof_layout(&self) -> Vec<ProofElement> {
        Vec::new()
    }
    fn validate_proof_encoding(&self, _: &[u8]) -> std::result::Result<(), AdapterError> {
        Ok(())
    }
    fn point_variants(
        &self,
        _: ElementKind,
        _: &[u8],
        _: &mut SplitMix64,
    ) -> Vec<(MutationKind, Vec<u8>)> {
        Vec::new()
    }
    fn infinity_encoding(&self, _: ElementKind) -> Option<Vec<u8>> {
        None
    }
    fn scalar_modulus_be(&self) -> Option<[u8; 32]> {
        None
    }
    fn public_input_size(&self) -> usize {
        32
    }
}

#[test]
fn alias_check_is_unsupported_without_a_scalar_modulus() {
    let make = || FakePool::boxed(Flaws::default());
    let out = run_pool_checks(&NoModulus, &make, &FakeFactory, &PoolCheckConfig::new(1)).unwrap();
    assert_eq!(
        status(&out, CHECK_NULLIFIER_ALIAS),
        CheckStatus::Unsupported
    );
}

#[test]
fn invalid_probe_depths_are_rejected() {
    let make = || FakePool::boxed(Flaws::default());
    for depth in [0u32, 1025] {
        let mut config = PoolCheckConfig::new(1);
        config.stale_probe_depth = depth;
        assert!(matches!(
            run_pool_checks(&Groth16Bn254Adapter, &make, &FakeFactory, &config),
            Err(Error::InvalidTarget(_))
        ));
    }
}

#[test]
fn pool_checks_are_deterministic() {
    let flaws = Flaws {
        allow_reuse: true,
        alias_ok: true,
        ..Flaws::default()
    };
    let a = run(flaws, PoolCheckConfig::new(3));
    let b = run(flaws, PoolCheckConfig::new(3));
    assert_eq!(a.findings, b.findings);
}

struct ToyFactory(ToyWithdrawSetup);

impl ProofFactory for ToyFactory {
    fn prove(&self, note: u64, recipient: &Recipient, amount: i128) -> Result<ProvedNote> {
        let mut amount_scalar = [0u8; 32];
        amount_scalar[16..].copy_from_slice(&(amount as u128).to_be_bytes());
        let proved = self
            .0
            .prove(note, recipient.scalar, amount_scalar, 99)
            .map_err(|e| Error::InvalidFixture(e.to_string()))?;
        Ok(ProvedNote {
            proof: proved.proof,
            root: proved.public_inputs[0].to_vec(),
            nullifier: proved.public_inputs[1].to_vec(),
        })
    }
}

fn reference_pool(setup: &ToyWithdrawSetup) -> Box<dyn PoolTarget> {
    let env = Env::default();
    env.mock_all_auths();
    let verifier = env.register(Verifier, (Bytes::from_slice(&env, &setup.vk_bytes),));
    let fingerprint = VerifierClient::new(&env, &verifier).vk_fingerprint();
    let admin = Address::generate(&env);
    let pool = env.register(Pool, (admin.clone(), verifier, fingerprint));
    Box::new(
        SorobanPoolTarget::new(
            env,
            pool,
            admin,
            PoolAbi::default(),
            Box::new(|env, address| recipient_to_scalar(env, address).to_array()),
        )
        .unwrap(),
    )
}

#[test]
fn the_reference_pool_passes_every_check_through_soroban_invocation() {
    let setup = ToyWithdrawSetup::new(1).unwrap();
    let make = || reference_pool(&setup);
    let factory = ToyFactory(ToyWithdrawSetup::new(1).unwrap());
    let mut config = PoolCheckConfig::new(1);
    config.root_history_limit = Some(soroban_zk_sentinel_reference::MAX_ROOTS);
    let out = run_pool_checks(&Groth16Bn254Adapter, &make, &factory, &config).unwrap();
    assert!(
        out.findings.is_empty(),
        "{:#?}",
        out.findings
            .iter()
            .map(|f| (&f.rule_id, &f.evidence))
            .collect::<Vec<_>>()
    );
    for id in [
        CHECK_POOL_BASELINE,
        CHECK_NULLIFIER_SINGLE_USE,
        CHECK_NULLIFIER_ALIAS,
        CHECK_UNKNOWN_ROOT,
        CHECK_STALE_ROOT,
        CHECK_RECIPIENT_BINDING,
        CHECK_AMOUNT_BINDING,
        CHECK_FAILED_ATOMICITY,
    ] {
        assert_eq!(status(&out, id), CheckStatus::Executed, "{id}");
    }
}

#[test]
fn soroban_pool_target_rejects_invalid_function_names() {
    let setup = ToyWithdrawSetup::new(1).unwrap();
    let env = Env::default();
    let verifier = env.register(Verifier, (Bytes::from_slice(&env, &setup.vk_bytes),));
    let admin = Address::generate(&env);
    let abi = PoolAbi {
        deposit: "bad name".to_owned(),
        ..PoolAbi::default()
    };
    let result = SorobanPoolTarget::new(env, verifier, admin, abi, Box::new(|_, _| [0u8; 32]));
    assert!(matches!(result, Err(Error::InvalidTarget(_))));
}

struct FakeAdapter {
    mode: Malleation,
}

#[derive(Clone, Copy)]
enum Malleation {
    Valid,
    Broken,
}

impl ProofAdapter for FakeAdapter {
    fn backend(&self) -> Backend {
        Backend::Groth16Bn254
    }
    fn proof_layout(&self) -> Vec<ProofElement> {
        Vec::new()
    }
    fn validate_proof_encoding(&self, _: &[u8]) -> std::result::Result<(), AdapterError> {
        Ok(())
    }
    fn point_variants(
        &self,
        _: ElementKind,
        _: &[u8],
        _: &mut SplitMix64,
    ) -> Vec<(MutationKind, Vec<u8>)> {
        Vec::new()
    }
    fn infinity_encoding(&self, _: ElementKind) -> Option<Vec<u8>> {
        None
    }
    fn scalar_modulus_be(&self) -> Option<[u8; 32]> {
        Some(FR_MODULUS_BE)
    }
    fn public_input_size(&self) -> usize {
        32
    }
    fn malleate_proof(&self, proof: &[u8]) -> Option<Vec<u8>> {
        let mut out = proof.to_vec();
        out[200] ^= 0x55;
        out[255] = checksum(&out[..255]);
        if matches!(self.mode, Malleation::Broken) {
            out[255] ^= 0x01;
        }
        Some(out)
    }
}

fn malleability(
    flaws: Flaws,
    adapter: &dyn ProofAdapter,
) -> soroban_zk_sentinel_checks::CampaignOutput {
    let make = move || FakePool::boxed(flaws);
    run_malleability_check(adapter, &make, &FakeFactory, 1).unwrap()
}

#[test]
fn malleability_replay_is_detected_only_when_uniqueness_depends_on_proof_bytes() {
    let adapter = FakeAdapter {
        mode: Malleation::Valid,
    };
    let clean = malleability(Flaws::default(), &adapter);
    assert!(clean.findings.is_empty());
    assert_eq!(status(&clean, CHECK_MALLEABILITY), CheckStatus::Executed);
    let flawed = malleability(
        Flaws {
            dedupe_by_proof: true,
            ..Flaws::default()
        },
        &adapter,
    );
    assert_eq!(rules(&flawed), vec![RULE_MALLEABLE_REPLAY]);
    assert_eq!(
        flawed.findings[0].vulnerability_class.as_deref(),
        Some("malleable_proof")
    );
}

#[test]
fn malleability_is_unsupported_or_skipped_when_it_cannot_be_exercised() {
    let unsupported = malleability(Flaws::default(), &NoModulus);
    assert_eq!(
        status(&unsupported, CHECK_MALLEABILITY),
        CheckStatus::Unsupported
    );
    let broken = malleability(
        Flaws::default(),
        &FakeAdapter {
            mode: Malleation::Broken,
        },
    );
    assert_eq!(status(&broken, CHECK_MALLEABILITY), CheckStatus::Skipped);
    assert!(broken.findings.is_empty());
}

#[test]
fn the_reference_pool_resists_real_groth16_proof_malleability() {
    let setup = ToyWithdrawSetup::new(1).unwrap();
    let make = || reference_pool(&setup);
    let factory = ToyFactory(ToyWithdrawSetup::new(1).unwrap());
    let out = run_malleability_check(&Groth16Bn254Adapter, &make, &factory, 1).unwrap();
    assert!(out.findings.is_empty());
    assert_eq!(status(&out, CHECK_MALLEABILITY), CheckStatus::Executed);
}

#[test]
fn a_pool_that_ignores_the_verifier_is_caught_by_the_invalid_proof_check() {
    let out = run(
        Flaws {
            ignore_verification: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert!(
        rules(&out).contains(&RULE_POOL_INVALID_PROOF),
        "{:?}",
        rules(&out)
    );
    let finding = out
        .findings
        .iter()
        .find(|f| f.rule_id == RULE_POOL_INVALID_PROOF)
        .unwrap();
    assert_eq!(finding.severity, Severity::Critical);
    assert!(finding.evidence.as_deref().unwrap().contains("empty proof"));
}

#[test]
fn non_positive_amounts_are_detected_and_a_correct_pool_rejects_them() {
    let out = run(
        Flaws {
            allow_nonpositive: true,
            ..Flaws::default()
        },
        PoolCheckConfig::new(1),
    );
    assert_eq!(rules(&out), vec![RULE_NONPOSITIVE_AMOUNT]);
    assert_eq!(
        out.findings[0].vulnerability_class.as_deref(),
        Some("public_input_range")
    );
    assert!(
        run(Flaws::default(), PoolCheckConfig::new(1))
            .findings
            .is_empty()
    );
}

struct NoZeroProofs;

impl ProofFactory for NoZeroProofs {
    fn prove(&self, note: u64, recipient: &Recipient, amount: i128) -> Result<ProvedNote> {
        if amount <= 0 {
            return Err(Error::InvalidFixture("positive amounts only".to_owned()));
        }
        FakeFactory.prove(note, recipient, amount)
    }
}

#[test]
fn the_amount_check_is_unsupported_when_the_factory_cannot_prove_such_amounts() {
    let make = || FakePool::boxed(Flaws::default());
    let out = run_pool_checks(
        &Groth16Bn254Adapter,
        &make,
        &NoZeroProofs,
        &PoolCheckConfig::new(1),
    )
    .unwrap();
    assert_eq!(
        status(&out, CHECK_NONPOSITIVE_AMOUNT),
        CheckStatus::Unsupported
    );
}
