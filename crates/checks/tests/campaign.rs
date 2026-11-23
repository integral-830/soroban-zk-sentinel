use std::sync::OnceLock;

use ark_bn254::Fr;
use soroban_sdk::{Bytes, BytesN, Env, contract, contractimpl};
use soroban_zk_sentinel_checks::campaign::{
    CHECK_BASELINE, CHECK_INPUT_BOUNDARIES, CHECK_INPUT_MUTATION, CHECK_PROOF_MUTATION,
    RULE_BASELINE_REJECTED, RULE_INPUT_MUTATION_ACCEPTED, RULE_INPUT_NONCANONICAL_ACCEPTED,
    RULE_PROOF_MUTATION_ACCEPTED, RULE_VERIFIER_PANIC,
};
use soroban_zk_sentinel_checks::{
    CampaignConfig, Outcome, SorobanContractTarget, ValidFixture, VerifierTarget,
    run_verifier_campaign,
};
use soroban_zk_sentinel_core::adapter::{
    AdapterError, ElementKind, MutationKind, ProofAdapter, ProofElement,
};
use soroban_zk_sentinel_core::rng::SplitMix64;
use soroban_zk_sentinel_core::{Backend, CheckStatus, Error, FindingClass, Severity};
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;
use soroban_zk_sentinel_groth16_bn254::encoding::encode_fr;
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;
use soroban_zk_sentinel_reference::{FR_MODULUS_BE, Verifier};

struct Material {
    setup: ToyWithdrawSetup,
    fixture: ValidFixture,
}

fn material() -> &'static Material {
    static CELL: OnceLock<Material> = OnceLock::new();
    CELL.get_or_init(|| {
        let setup = ToyWithdrawSetup::new(1).unwrap();
        let proof = setup
            .prove(
                7,
                encode_fr(&Fr::from(12345u64)),
                encode_fr(&Fr::from(1000u64)),
                2,
            )
            .unwrap();
        let fixture = ValidFixture {
            backend: Backend::Groth16Bn254,
            proof: proof.proof.clone(),
            public_inputs: proof.public_inputs.iter().map(|i| i.to_vec()).collect(),
            vk_fingerprint: None,
            protocol: "26".to_owned(),
            source: "arkworks toy withdraw circuit, seed 1".to_owned(),
        };
        Material { setup, fixture }
    })
}

fn config() -> CampaignConfig {
    CampaignConfig {
        seed: 5,
        max_mutations: 300,
    }
}

struct Scripted<F: Fn(&[u8], &[Vec<u8>]) -> Outcome>(F);

impl<F: Fn(&[u8], &[Vec<u8>]) -> Outcome> VerifierTarget for Scripted<F> {
    fn verify(&self, proof: &[u8], inputs: &[Vec<u8>]) -> Outcome {
        (self.0)(proof, inputs)
    }
}

fn reduce_once(value: &[u8]) -> Vec<u8> {
    if value.len() != 32 || value < FR_MODULUS_BE.as_slice() {
        return value.to_vec();
    }
    let mut out = value.to_vec();
    let mut borrow = 0i16;
    for i in (0..32).rev() {
        let mut diff = out[i] as i16 - FR_MODULUS_BE[i] as i16 - borrow;
        borrow = if diff < 0 {
            diff += 256;
            1
        } else {
            0
        };
        out[i] = diff as u8;
    }
    out
}

#[test]
fn a_target_that_accepts_everything_is_reported_for_every_attack_family() {
    let m = material();
    let target = Scripted(|_: &[u8], _: &[Vec<u8>]| Outcome::Accepted);
    let out = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, config()).unwrap();
    for rule in [
        RULE_PROOF_MUTATION_ACCEPTED,
        RULE_INPUT_MUTATION_ACCEPTED,
        RULE_INPUT_NONCANONICAL_ACCEPTED,
    ] {
        assert!(
            out.findings.iter().any(|f| f.rule_id == rule),
            "missing {rule}"
        );
    }
    assert!(
        out.findings
            .iter()
            .all(|f| f.class == FindingClass::ConfirmedRuntimeViolation)
    );
    assert!(
        out.findings
            .iter()
            .any(|f| f.severity == Severity::Critical)
    );
    assert!(
        out.findings
            .iter()
            .all(|f| f.reproduction.is_some() && f.fix_hint.is_some())
    );
}

#[test]
fn a_target_that_rejects_everything_is_not_a_passing_security_test() {
    let m = material();
    let target = Scripted(|_: &[u8], _: &[Vec<u8>]| Outcome::RejectedFalse);
    let out = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, config()).unwrap();
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].rule_id, RULE_BASELINE_REJECTED);
    let skipped: Vec<_> = out
        .checks
        .iter()
        .filter(|c| c.status == CheckStatus::Skipped)
        .collect();
    assert_eq!(skipped.len(), 2);
    assert!(
        skipped
            .iter()
            .all(|c| c.reason.as_deref().unwrap().contains("baseline"))
    );
    assert!(!out.stats.contains_key("proof_mutations_run"));
}

#[test]
fn a_target_that_ignores_public_inputs_is_reported_as_altered_input_acceptance() {
    let m = material();
    let valid = m.fixture.proof.clone();
    let target = Scripted(move |proof: &[u8], _: &[Vec<u8>]| {
        if proof == valid.as_slice() {
            Outcome::Accepted
        } else {
            Outcome::RejectedFalse
        }
    });
    let out = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, config()).unwrap();
    assert!(
        !out.findings
            .iter()
            .any(|f| f.rule_id == RULE_PROOF_MUTATION_ACCEPTED)
    );
    assert!(
        out.findings
            .iter()
            .any(|f| f.rule_id == RULE_INPUT_MUTATION_ACCEPTED && f.severity == Severity::Critical)
    );
}

#[test]
fn a_target_that_reduces_inputs_leniently_is_reported_for_non_canonical_aliases_only() {
    let m = material();
    let valid_inputs = m.fixture.public_inputs.clone();
    let valid_proof = m.fixture.proof.clone();
    let target = Scripted(move |proof: &[u8], inputs: &[Vec<u8>]| {
        let reduced: Vec<Vec<u8>> = inputs.iter().map(|i| reduce_once(i)).collect();
        if proof == valid_proof.as_slice() && reduced == valid_inputs {
            Outcome::Accepted
        } else {
            Outcome::RejectedFalse
        }
    });
    let out = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, config()).unwrap();
    assert_eq!(
        out.findings.len(),
        1,
        "{:?}",
        out.findings.iter().map(|f| &f.title).collect::<Vec<_>>()
    );
    let finding = &out.findings[0];
    assert_eq!(finding.rule_id, RULE_INPUT_NONCANONICAL_ACCEPTED);
    assert_eq!(
        finding.vulnerability_class.as_deref(),
        Some("public_input_range")
    );
    assert!(finding.requirements.contains(&"FR-12".to_owned()));
}

#[test]
fn untyped_panics_on_malformed_data_are_reported_as_low_heuristic_findings() {
    let m = material();
    let valid = m.fixture.proof.clone();
    let target = Scripted(move |proof: &[u8], _: &[Vec<u8>]| {
        if proof == valid.as_slice() {
            Outcome::Accepted
        } else if proof.len() != valid.len() {
            Outcome::Panicked("slice".to_owned())
        } else {
            Outcome::RejectedFalse
        }
    });
    let out = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, config()).unwrap();
    let panic = out
        .findings
        .iter()
        .find(|f| f.rule_id == RULE_VERIFIER_PANIC)
        .unwrap();
    assert_eq!(panic.class, FindingClass::HeuristicSuspicion);
    assert_eq!(panic.severity, Severity::Low);
}

struct NoModulus;

impl ProofAdapter for NoModulus {
    fn backend(&self) -> Backend {
        Backend::Groth16Bn254
    }
    fn proof_layout(&self) -> Vec<ProofElement> {
        Groth16Bn254Adapter.proof_layout()
    }
    fn validate_proof_encoding(&self, p: &[u8]) -> Result<(), AdapterError> {
        Groth16Bn254Adapter.validate_proof_encoding(p)
    }
    fn point_variants(
        &self,
        k: ElementKind,
        v: &[u8],
        r: &mut SplitMix64,
    ) -> Vec<(MutationKind, Vec<u8>)> {
        Groth16Bn254Adapter.point_variants(k, v, r)
    }
    fn infinity_encoding(&self, k: ElementKind) -> Option<Vec<u8>> {
        Groth16Bn254Adapter.infinity_encoding(k)
    }
    fn scalar_modulus_be(&self) -> Option<[u8; 32]> {
        None
    }
    fn public_input_size(&self) -> usize {
        32
    }
}

#[test]
fn unsupported_boundary_checks_are_recorded_not_skipped_silently() {
    let m = material();
    let valid = m.fixture.proof.clone();
    let target = Scripted(move |p: &[u8], _: &[Vec<u8>]| {
        if p == valid.as_slice() {
            Outcome::Accepted
        } else {
            Outcome::RejectedFalse
        }
    });
    let out = run_verifier_campaign(&NoModulus, &target, &m.fixture, config()).unwrap();
    let record = out
        .checks
        .iter()
        .find(|c| c.check_id == CHECK_INPUT_BOUNDARIES)
        .unwrap();
    assert_eq!(record.status, CheckStatus::Unsupported);
    assert!(record.reason.as_deref().unwrap().contains("modulus"));
}

#[test]
fn invalid_fixtures_are_errors_not_findings() {
    let m = material();
    let target = Scripted(|_: &[u8], _: &[Vec<u8>]| Outcome::Accepted);
    let mut wrong_backend = m.fixture.clone();
    wrong_backend.backend = Backend::UltraHonk;
    assert!(matches!(
        run_verifier_campaign(&Groth16Bn254Adapter, &target, &wrong_backend, config()),
        Err(Error::InvalidFixture(_))
    ));
    let mut garbage = m.fixture.clone();
    garbage.proof = vec![1, 2, 3];
    assert!(matches!(
        run_verifier_campaign(&Groth16Bn254Adapter, &target, &garbage, config()),
        Err(Error::InvalidFixture(_))
    ));
}

#[test]
fn mutation_counts_are_bounded_and_runs_are_deterministic() {
    let m = material();
    let target = Scripted(|_: &[u8], _: &[Vec<u8>]| Outcome::Accepted);
    let small = CampaignConfig {
        seed: 5,
        max_mutations: 7,
    };
    let a = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, small).unwrap();
    assert_eq!(a.stats["proof_mutations_run"], "7");
    assert_eq!(a.stats["input_mutations_run"], "7");
    let b = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, small).unwrap();
    assert_eq!(a.findings, b.findings);
    assert_eq!(a.stats, b.stats);
}

fn soroban_world() -> (Env, soroban_sdk::Address) {
    let env = Env::default();
    let m = material();
    let address = env.register(Verifier, (Bytes::from_slice(&env, &m.setup.vk_bytes),));
    (env, address)
}

#[test]
fn the_reference_verifier_passes_the_full_campaign_through_soroban_invocation() {
    let m = material();
    let (env, address) = soroban_world();
    let target = SorobanContractTarget::new(env, address, "verify").unwrap();
    assert_eq!(
        target.verify(&m.fixture.proof, &m.fixture.public_inputs),
        Outcome::Accepted
    );
    let out = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, config()).unwrap();
    assert!(
        out.findings.is_empty(),
        "{:#?}",
        out.findings
            .iter()
            .map(|f| (&f.rule_id, &f.evidence))
            .collect::<Vec<_>>()
    );
    for id in [CHECK_BASELINE, CHECK_PROOF_MUTATION, CHECK_INPUT_MUTATION] {
        let record = out.checks.iter().find(|c| c.check_id == id).unwrap();
        assert_eq!(record.status, CheckStatus::Executed);
    }
    assert!(
        out.checks
            .iter()
            .all(|c| c.check_id != CHECK_INPUT_BOUNDARIES)
    );
    assert!(out.stats["proof_mutations_run"].parse::<usize>().unwrap() >= 30);
}

#[contract]
struct AcceptAll;

#[contractimpl]
impl AcceptAll {
    pub fn verify(_env: Env, _proof: Bytes, _inputs: soroban_sdk::Vec<BytesN<32>>) -> bool {
        true
    }
}

#[contract]
struct PanicsOnBadLength;

#[contractimpl]
impl PanicsOnBadLength {
    pub fn verify(_env: Env, proof: Bytes, _inputs: soroban_sdk::Vec<BytesN<32>>) -> bool {
        if proof.len() != 256 {
            panic!("bad length");
        }
        proof.get(0) == Some(0x07)
    }
}

#[test]
fn a_soroban_contract_that_accepts_everything_is_caught_end_to_end() {
    let m = material();
    let env = Env::default();
    let address = env.register(AcceptAll, ());
    let target = SorobanContractTarget::new(env, address, "verify").unwrap();
    let out = run_verifier_campaign(&Groth16Bn254Adapter, &target, &m.fixture, config()).unwrap();
    assert!(
        out.findings
            .iter()
            .any(|f| f.rule_id == RULE_PROOF_MUTATION_ACCEPTED)
    );
}

#[test]
fn soroban_panics_are_classified_as_untyped_aborts() {
    let m = material();
    let env = Env::default();
    let address = env.register(PanicsOnBadLength, ());
    let target = SorobanContractTarget::new(env, address, "verify").unwrap();
    let outcome = target.verify(&m.fixture.proof[..10], &m.fixture.public_inputs);
    assert!(matches!(outcome, Outcome::Panicked(_)), "{outcome:?}");
}

#[test]
fn invalid_target_names_and_missing_functions_are_controlled() {
    let m = material();
    let (env, address) = soroban_world();
    for bad in [
        "",
        "has space",
        "way_too_long_function_name_over_thirty_two_chars",
        "semi;colon",
    ] {
        assert!(matches!(
            SorobanContractTarget::new(env.clone(), address.clone(), bad),
            Err(Error::InvalidTarget(_))
        ));
    }
    let target = SorobanContractTarget::new(env, address, "does_not_exist").unwrap();
    let outcome = target.verify(&m.fixture.proof, &m.fixture.public_inputs);
    assert!(!outcome.is_accepted(), "{outcome:?}");
}
