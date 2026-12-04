use soroban_zk_sentinel_core::adapter::ProofAdapter;
use soroban_zk_sentinel_core::{
    CheckRecord, Confidence, Error, Finding, FindingClass, Reproduction, Result, Severity,
    VulnClass,
};

use crate::campaign::{CampaignOutput, hex};
use crate::target::{Outcome, Resources};

pub const CHECK_POOL_BASELINE: &str = "pool-valid-withdrawal-baseline";
pub const CHECK_NULLIFIER_SINGLE_USE: &str = "nullifier-single-use";
pub const CHECK_NULLIFIER_ALIAS: &str = "nullifier-canonical-alias";
pub const CHECK_UNKNOWN_ROOT: &str = "unknown-root-rejected";
pub const CHECK_STALE_ROOT: &str = "stale-root-window";
pub const CHECK_RECIPIENT_BINDING: &str = "proof-recipient-binding";
pub const CHECK_AMOUNT_BINDING: &str = "proof-amount-binding";
pub const CHECK_FAILED_ATOMICITY: &str = "failed-withdrawal-atomicity";
pub const CHECK_CHAIN_CONTRACT_BINDING: &str = "chain-contract-binding";
pub const CHECK_FORCED_PAYOUT_FAILURE: &str = "atomicity-forced-payout-failure";
pub const CHECK_MALLEABILITY: &str = "proof-malleability-replay";
pub const CHECK_INVALID_PROOF: &str = "pool-rejects-invalid-proof";
pub const CHECK_NONPOSITIVE_AMOUNT: &str = "non-positive-amount-rejected";

pub const RULE_POOL_BASELINE_REJECTED: &str = "ZKS-POOL-BASELINE-REJECTED";
pub const RULE_NULLIFIER_REUSE: &str = "ZKS-NULLIFIER-REUSE";
pub const RULE_NULLIFIER_ALIAS: &str = "ZKS-NULLIFIER-ALIAS-ACCEPTED";
pub const RULE_ROOT_UNKNOWN: &str = "ZKS-ROOT-UNKNOWN-ACCEPTED";
pub const RULE_ROOT_STALE: &str = "ZKS-ROOT-STALE-ACCEPTED";
pub const RULE_ROOT_UNBOUNDED: &str = "ZKS-ROOT-HISTORY-UNBOUNDED";
pub const RULE_UNBOUND_RECIPIENT: &str = "ZKS-PROOF-UNBOUND-RECIPIENT";
pub const RULE_UNBOUND_AMOUNT: &str = "ZKS-PROOF-UNBOUND-AMOUNT";
pub const RULE_NULLIFIER_BURNED: &str = "ZKS-NULLIFIER-BURNED-BY-FAILURE";
pub const RULE_MALLEABLE_REPLAY: &str = "ZKS-PROOF-MALLEABLE-REPLAY";
pub const RULE_POOL_INVALID_PROOF: &str = "ZKS-POOL-INVALID-PROOF-ACCEPTED";
pub const RULE_NONPOSITIVE_AMOUNT: &str = "ZKS-AMOUNT-NONPOSITIVE-ACCEPTED";

pub const DEFAULT_STALE_PROBE_DEPTH: u32 = 64;
pub const MAX_STALE_PROBE_DEPTH: u32 = 1024;
const BASE_AMOUNT: i128 = 1000;
const NOTE: u64 = 7;

#[derive(Debug, Clone)]
pub struct Recipient {
    pub id: u32,
    pub scalar: [u8; 32],
}

#[derive(Debug, Clone)]
pub struct Withdrawal {
    pub proof: Vec<u8>,
    pub root: Vec<u8>,
    pub nullifier: Vec<u8>,
    pub recipient: u32,
    pub amount: i128,
}

pub trait PoolTarget {
    fn recipient(&self, index: u32) -> Recipient;
    fn deposit_root(&self, root: &[u8]) -> Outcome;
    fn withdraw(&self, withdrawal: &Withdrawal) -> Outcome;
    fn is_spent(&self, nullifier: &[u8]) -> Option<bool>;
    fn balance(&self, recipient: u32) -> Option<i128>;
    fn withdraw_with_payout_failure(&self, _withdrawal: &Withdrawal) -> Option<Outcome> {
        None
    }
    fn withdraw_measured(&self, withdrawal: &Withdrawal) -> (Outcome, Option<Resources>) {
        (self.withdraw(withdrawal), None)
    }
}

#[derive(Debug, Clone)]
pub struct ProvedNote {
    pub proof: Vec<u8>,
    pub root: Vec<u8>,
    pub nullifier: Vec<u8>,
}

pub trait ProofFactory {
    fn prove(&self, note: u64, recipient: &Recipient, amount: i128) -> Result<ProvedNote>;
}

#[derive(Debug, Clone)]
pub struct PoolCheckConfig {
    pub seed: u64,
    pub root_history_limit: Option<u32>,
    pub stale_probe_depth: u32,
}

impl PoolCheckConfig {
    pub fn new(seed: u64) -> Self {
        PoolCheckConfig {
            seed,
            root_history_limit: None,
            stale_probe_depth: DEFAULT_STALE_PROBE_DEPTH,
        }
    }
}

pub type PoolFactory<'a> = &'a dyn Fn() -> Box<dyn PoolTarget>;

fn add_be(a: &[u8], b: &[u8; 32]) -> Option<Vec<u8>> {
    if a.len() != 32 {
        return None;
    }
    let mut out = vec![0u8; 32];
    let mut carry = 0u16;
    for i in (0..32).rev() {
        let sum = a[i] as u16 + b[i] as u16 + carry;
        out[i] = (sum & 0xff) as u8;
        carry = sum >> 8;
    }
    if carry == 0 { Some(out) } else { None }
}

fn filler_root(index: u32) -> [u8; 32] {
    let mut root = [0u8; 32];
    root[24..28].copy_from_slice(&0xfeed_0000u32.to_be_bytes());
    root[28..32].copy_from_slice(&index.to_be_bytes());
    root
}

struct Scenario<'a> {
    pool: Box<dyn PoolTarget>,
    factory: &'a dyn ProofFactory,
}

impl<'a> Scenario<'a> {
    fn new(new_pool: PoolFactory<'_>, factory: &'a dyn ProofFactory) -> Self {
        Scenario {
            pool: new_pool(),
            factory,
        }
    }

    fn note(&self, recipient_index: u32, amount: i128) -> Result<(Recipient, ProvedNote)> {
        let recipient = self.pool.recipient(recipient_index);
        let proved = self.factory.prove(NOTE, &recipient, amount)?;
        Ok((recipient, proved))
    }

    fn withdrawal(proved: &ProvedNote, recipient: u32, amount: i128) -> Withdrawal {
        Withdrawal {
            proof: proved.proof.clone(),
            root: proved.root.clone(),
            nullifier: proved.nullifier.clone(),
            recipient,
            amount,
        }
    }
}

fn violation(
    rule: &str,
    class: VulnClass,
    severity: Severity,
    text: (&str, &str, &str),
    evidence: String,
    seed: u64,
) -> Finding {
    let (title, description, fix) = text;
    Finding::new(
        rule,
        FindingClass::ConfirmedRuntimeViolation,
        severity,
        Confidence::High,
        title,
        description,
    )
    .with_requirements(class.requirements())
    .with_vulnerability_class(class.slug())
    .with_evidence(evidence)
    .with_reproduction(Reproduction {
        seed: Some(seed),
        input_hex: None,
        command: None,
    })
    .with_fix_hint(fix)
}

pub fn run_pool_checks(
    adapter: &dyn ProofAdapter,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    config: &PoolCheckConfig,
) -> Result<CampaignOutput> {
    if config.stale_probe_depth == 0 || config.stale_probe_depth > MAX_STALE_PROBE_DEPTH {
        return Err(Error::InvalidTarget(format!(
            "stale_probe_depth must be between 1 and {MAX_STALE_PROBE_DEPTH}"
        )));
    }
    let seed = config.seed;
    let mut out = CampaignOutput::default();
    out.stats.insert("pool_note".to_owned(), NOTE.to_string());

    let baseline = Scenario::new(new_pool, factory);
    let (recipient, proved) = baseline.note(1, BASE_AMOUNT)?;
    let deposit = baseline.pool.deposit_root(&proved.root);
    let first = baseline
        .pool
        .withdraw(&Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT));
    out.checks
        .push(CheckRecord::executed(CHECK_POOL_BASELINE, &["FR-04"]));
    if !deposit.is_accepted() || !first.is_accepted() {
        out.findings.push(
            Finding::new(
                RULE_POOL_BASELINE_REJECTED,
                FindingClass::ConfirmedRuntimeViolation,
                Severity::High,
                Confidence::High,
                "Valid withdrawal was not accepted by a fresh pool",
                "A withdrawal with a valid proof for a deposited root was not accepted, so the pool checks would not be meaningful.",
            )
            .with_requirements(&["FR-04"])
            .with_evidence(format!(
                "deposit: {}; withdrawal: {}",
                deposit.describe(),
                first.describe()
            )),
        );
        let reason = "the valid withdrawal baseline was not accepted".to_owned();
        for (id, fr) in [
            (CHECK_NULLIFIER_SINGLE_USE, "FR-10"),
            (CHECK_NULLIFIER_ALIAS, "FR-12"),
            (CHECK_UNKNOWN_ROOT, "FR-13"),
            (CHECK_STALE_ROOT, "FR-13"),
            (CHECK_RECIPIENT_BINDING, "FR-16"),
            (CHECK_AMOUNT_BINDING, "FR-16"),
            (CHECK_FAILED_ATOMICITY, "FR-11"),
            (CHECK_INVALID_PROOF, "FR-05"),
            (CHECK_NONPOSITIVE_AMOUNT, "FR-06"),
        ] {
            out.checks
                .push(CheckRecord::skipped(id, &[fr], reason.clone())?);
        }
        return Ok(out);
    }

    single_use(&mut out, new_pool, factory, seed)?;
    canonical_alias(&mut out, adapter, new_pool, factory, seed)?;
    unknown_root(&mut out, new_pool, factory, seed)?;
    stale_root(&mut out, new_pool, factory, config)?;
    binding(&mut out, new_pool, factory, seed)?;
    failed_atomicity(&mut out, new_pool, factory, seed)?;
    invalid_proof(&mut out, new_pool, factory, seed)?;
    nonpositive_amount(&mut out, new_pool, factory, seed)?;

    out.checks.push(CheckRecord::unsupported(
        CHECK_CHAIN_CONTRACT_BINDING,
        &["FR-16"],
        "the proof factory only produces proofs bound to recipient and amount; chain and contract identifier binding is not exercised",
    )?);
    let hook_available = {
        let scenario = Scenario::new(new_pool, factory);
        let (recipient, proved) = scenario.note(1, BASE_AMOUNT)?;
        scenario.pool.deposit_root(&proved.root);
        scenario
            .pool
            .withdraw_with_payout_failure(&Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT))
            .is_some()
    };
    if hook_available {
        forced_payout_failure(&mut out, new_pool, factory, seed)?;
    } else {
        out.checks.push(CheckRecord::unsupported(
            CHECK_FORCED_PAYOUT_FAILURE,
            &["FR-11"],
            "the target provides no failure-injection hook for the payout step",
        )?);
    }
    Ok(out)
}

fn single_use(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    out.checks.push(CheckRecord::executed(
        CHECK_NULLIFIER_SINGLE_USE,
        &["FR-10"],
    ));
    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    s.pool.deposit_root(&proved.root);
    let w = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
    s.pool.withdraw(&w);
    let replay = s.pool.withdraw(&w);
    let other = s.pool.recipient(2);
    let second_proof = factory.prove(NOTE, &other, BASE_AMOUNT)?;
    let other_recipient =
        s.pool
            .withdraw(&Scenario::withdrawal(&second_proof, other.id, BASE_AMOUNT));
    let mut evidence = Vec::new();
    if replay.is_accepted() {
        evidence.push("the identical withdrawal was accepted a second time".to_owned());
    }
    if other_recipient.is_accepted() {
        evidence.push(
            "a new proof for the same note and a different recipient was accepted after the note was spent"
                .to_owned(),
        );
    }
    if !evidence.is_empty() {
        out.findings.push(violation(
RULE_NULLIFIER_REUSE,
VulnClass::NullifierReuseAliasing,
Severity::Critical,
("A spent nullifier was accepted again", "The pool accepted a second withdrawal for a note whose nullifier had already been consumed, allowing the same deposit to be withdrawn repeatedly.", "Record the canonical nullifier in persistent storage and reject any withdrawal whose nullifier is already recorded."),
evidence.join("\n"),
seed,
));
    }
    Ok(())
}

fn canonical_alias(
    out: &mut CampaignOutput,
    adapter: &dyn ProofAdapter,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    let Some(modulus) = adapter.scalar_modulus_be() else {
        out.checks.push(CheckRecord::unsupported(
            CHECK_NULLIFIER_ALIAS,
            &["FR-12"],
            "the adapter does not expose a scalar field modulus, so non-canonical aliases cannot be built",
        )?);
        return Ok(());
    };
    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    s.pool.deposit_root(&proved.root);
    let canonical = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
    let first = s.pool.withdraw(&canonical);
    let Some(alias_nullifier) = add_be(&proved.nullifier, &modulus) else {
        out.checks.push(CheckRecord::unsupported(
            CHECK_NULLIFIER_ALIAS,
            &["FR-12"],
            "the nullifier is not a 32-byte value or its alias does not fit in 32 bytes",
        )?);
        return Ok(());
    };
    out.checks
        .push(CheckRecord::executed(CHECK_NULLIFIER_ALIAS, &["FR-12"]));
    let mut aliased = canonical.clone();
    aliased.nullifier = alias_nullifier.clone();
    let second = s.pool.withdraw(&aliased);
    if first.is_accepted() && second.is_accepted() {
        out.findings.push(violation(
RULE_NULLIFIER_ALIAS,
VulnClass::NullifierReuseAliasing,
Severity::Critical,
("A non-canonical nullifier alias bypassed replay protection", "After a withdrawal with the canonical nullifier, the same proof was accepted with the nullifier plus the field modulus. Both encodings denote the same field element, so the note was spent twice.", "Reject nullifiers that are not fully reduced below the field modulus before recording or comparing them."),
format!(
                "canonical nullifier {}\naccepted alias {}",
                hex(&proved.nullifier),
                hex(&alias_nullifier)
            ),
seed,
));
    }
    Ok(())
}

fn unknown_root(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    out.checks
        .push(CheckRecord::executed(CHECK_UNKNOWN_ROOT, &["FR-13"]));
    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    let outcome = s
        .pool
        .withdraw(&Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT));
    if outcome.is_accepted() {
        out.findings.push(violation(
RULE_ROOT_UNKNOWN,
VulnClass::RootHandling,
Severity::Critical,
("A withdrawal against an unknown Merkle root was accepted", "A valid proof for a root that was never registered with the pool was accepted, so proofs can be built against attacker-chosen trees.", "Accept only roots that the pool recorded from its own deposits."),
format!("root {} was never deposited", hex(&proved.root)),
seed,
));
    }
    Ok(())
}

fn stale_root(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    config: &PoolCheckConfig,
) -> Result<()> {
    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    let first = s.pool.deposit_root(&proved.root);
    let depth = config
        .root_history_limit
        .unwrap_or(config.stale_probe_depth);
    if depth > MAX_STALE_PROBE_DEPTH {
        return Err(Error::InvalidTarget(format!(
            "root_history_limit must not exceed {MAX_STALE_PROBE_DEPTH}"
        )));
    }
    let mut accepted_fillers = first.is_accepted();
    for i in 0..depth {
        accepted_fillers &= s.pool.deposit_root(&filler_root(i)).is_accepted();
    }
    if !accepted_fillers {
        out.checks.push(CheckRecord::skipped(
            CHECK_STALE_ROOT,
            &["FR-13"],
            "the pool did not accept arbitrary filler roots, so root-history ageing could not be driven",
        )?);
        return Ok(());
    }
    out.checks
        .push(CheckRecord::executed(CHECK_STALE_ROOT, &["FR-13"]));
    let outcome = s
        .pool
        .withdraw(&Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT));
    if !outcome.is_accepted() {
        return Ok(());
    }
    match config.root_history_limit {
        Some(limit) => out.findings.push(violation(
RULE_ROOT_STALE,
VulnClass::RootHandling,
Severity::High,
("A root older than the declared history window was accepted", "The configured root-history limit is smaller than the age of the root that was accepted, so the stale-root window is not enforced.", "Keep a bounded root history and evict the oldest root when it is full."),
format!("the oldest root was accepted after {limit} newer roots (declared limit {limit})"),
config.seed,
)),
        None => out.findings.push(
            Finding::new(
                RULE_ROOT_UNBOUNDED,
                FindingClass::HeuristicSuspicion,
                Severity::Medium,
                Confidence::Medium,
                "Root history may be unbounded",
                "The oldest root was still accepted after many newer roots were registered. No history limit was configured, so this may be intended, but an unbounded history grows storage and lets very old proofs be replayed.",
            )
            .with_requirements(&["FR-13"])
            .with_vulnerability_class(VulnClass::RootHandling.slug())
            .with_evidence(format!(
                "the oldest root was accepted after {depth} newer roots"
            ))
            .with_fix_hint("Declare a bounded history window and enforce it; set root_history_limit in the configuration."),
        ),
    }
    Ok(())
}

fn binding(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    out.checks
        .push(CheckRecord::executed(CHECK_RECIPIENT_BINDING, &["FR-16"]));
    out.checks
        .push(CheckRecord::executed(CHECK_AMOUNT_BINDING, &["FR-16"]));

    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    s.pool.deposit_root(&proved.root);
    let thief = s.pool.recipient(9);
    let mut redirected = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
    redirected.recipient = thief.id;
    let redirect_outcome = s.pool.withdraw(&redirected);
    if redirect_outcome.is_accepted() {
        out.findings.push(violation(
RULE_UNBOUND_RECIPIENT,
VulnClass::UnboundProof,
Severity::Critical,
("A proof was accepted for a different recipient", "A proof generated for one recipient was accepted when the withdrawal named another recipient, so anyone who observes a withdrawal can redirect the funds.", "Include the recipient in the public inputs and recompute it from the call arguments inside the contract."),
"the recipient argument was changed after the proof was generated".to_owned(),
seed,
));
    }

    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    s.pool.deposit_root(&proved.root);
    let mut inflated = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
    inflated.amount = BASE_AMOUNT + 1;
    let inflated_outcome = s.pool.withdraw(&inflated);
    if inflated_outcome.is_accepted() {
        out.findings.push(violation(
RULE_UNBOUND_AMOUNT,
VulnClass::UnboundProof,
Severity::Critical,
("A proof was accepted for a different amount", "A proof generated for one amount was accepted when the withdrawal requested a larger amount, so withdrawals can be inflated.", "Include the amount in the public inputs and recompute it from the call arguments inside the contract."),
format!("proof for {BASE_AMOUNT} accepted for {}", BASE_AMOUNT + 1),
seed,
));
    }
    Ok(())
}

fn failed_atomicity(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    let probe = Scenario::new(new_pool, factory);
    let (probe_recipient, probe_note) = probe.note(1, BASE_AMOUNT)?;
    probe.pool.deposit_root(&probe_note.root);
    let _ = probe_recipient;
    if probe.pool.is_spent(&probe_note.nullifier).is_none() {
        out.checks.push(CheckRecord::unsupported(
            CHECK_FAILED_ATOMICITY,
            &["FR-11"],
            "the target does not expose a nullifier status query",
        )?);
        return Ok(());
    }
    out.checks
        .push(CheckRecord::executed(CHECK_FAILED_ATOMICITY, &["FR-11"]));

    let mut evidence: Vec<String> = Vec::new();
    for variant in ["last byte flipped", "zero-filled proof of the same length"] {
        let s = Scenario::new(new_pool, factory);
        let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
        s.pool.deposit_root(&proved.root);
        let mut broken = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
        if variant == "last byte flipped" {
            if let Some(last) = broken.proof.last_mut() {
                *last ^= 0x01;
            }
        } else {
            broken.proof.fill(0);
        }
        let balance_before = s.pool.balance(recipient.id);
        let failed = s.pool.withdraw(&broken);
        if failed.is_accepted() {
            continue;
        }
        let spent_after = s.pool.is_spent(&proved.nullifier);
        let balance_after = s.pool.balance(recipient.id);
        let honest = s
            .pool
            .withdraw(&Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT));
        if spent_after == Some(true) {
            evidence.push(format!(
                "{variant}: the nullifier was recorded as spent although the withdrawal did not succeed"
            ));
            if !honest.is_accepted() {
                evidence.push(format!(
                    "{variant}: the honest withdrawal with the valid proof was then refused"
                ));
            }
        }
        if balance_before.is_some() && balance_before != balance_after {
            evidence.push(format!(
                "{variant}: balances changed although the withdrawal did not succeed"
            ));
        }
    }
    if !evidence.is_empty() {
        out.findings.push(violation(
            RULE_NULLIFIER_BURNED,
            VulnClass::NonAtomicStateUpdate,
            Severity::Critical,
            (
                "A failed withdrawal changed pool state",
                "State was changed by a withdrawal that did not complete. An attacker can submit an invalid proof for a victim's public nullifier to burn it and block the real withdrawal.",
                "Verify the proof first and record the nullifier only on the success path, in the same call that moves the funds.",
            ),
            evidence.join("\n"),
            seed,
        ));
    }
    Ok(())
}

fn forced_payout_failure(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    out.checks.push(CheckRecord::executed(
        CHECK_FORCED_PAYOUT_FAILURE,
        &["FR-11"],
    ));
    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    s.pool.deposit_root(&proved.root);
    let w = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
    let Some(outcome) = s.pool.withdraw_with_payout_failure(&w) else {
        return Ok(());
    };
    let spent = s.pool.is_spent(&proved.nullifier);
    let balance = s.pool.balance(recipient.id);
    if spent == Some(true) && balance.unwrap_or(0) < BASE_AMOUNT {
        out.findings.push(violation(
RULE_NULLIFIER_BURNED,
VulnClass::NonAtomicStateUpdate,
Severity::Critical,
("Nullifier was recorded although the payout failed", "When the payout step was forced to fail, the nullifier stayed recorded while the recipient was not paid, so the note is lost.", "Make the nullifier write and the payout one atomic unit: revert the whole call if the payout fails."),
format!("forced payout failure outcome: {}", outcome.describe()),
seed,
));
    }
    Ok(())
}

pub fn run_malleability_check(
    adapter: &dyn ProofAdapter,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<CampaignOutput> {
    let mut out = CampaignOutput::default();

    let fresh = Scenario::new(new_pool, factory);
    let (recipient, proved) = fresh.note(1, BASE_AMOUNT)?;
    let Some(alternate) = adapter.malleate_proof(&proved.proof) else {
        out.checks.push(CheckRecord::unsupported(
            CHECK_MALLEABILITY,
            &["FR-07"],
            "the adapter defines no proof re-randomisation or malleation transform",
        )?);
        return Ok(out);
    };
    if alternate == proved.proof {
        out.checks.push(CheckRecord::skipped(
            CHECK_MALLEABILITY,
            &["FR-07"],
            "the malleation transform returned the original proof",
        )?);
        return Ok(out);
    }
    fresh.pool.deposit_root(&proved.root);
    let mut alternate_withdrawal = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
    alternate_withdrawal.proof = alternate.clone();
    if !fresh.pool.withdraw(&alternate_withdrawal).is_accepted() {
        out.checks.push(CheckRecord::skipped(
            CHECK_MALLEABILITY,
            &["FR-07"],
            "the alternate proof was not accepted by a fresh pool, so replay with it is not possible",
        )?);
        return Ok(out);
    }

    out.checks
        .push(CheckRecord::executed(CHECK_MALLEABILITY, &["FR-07"]));
    let s = Scenario::new(new_pool, factory);
    let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
    s.pool.deposit_root(&proved.root);
    let original = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
    let first = s.pool.withdraw(&original);
    let mut replay = original.clone();
    replay.proof = alternate;
    let second = s.pool.withdraw(&replay);
    if first.is_accepted() && second.is_accepted() {
        out.findings.push(violation(
            RULE_MALLEABLE_REPLAY,
            VulnClass::MalleableProof,
            Severity::Critical,
            (
                "A re-randomised proof bypassed replay protection",
                "After a withdrawal, an alternate valid encoding of the same proof was accepted for the same note. Replay protection that depends on proof bytes instead of the nullifier is bypassed by proof malleability.",
                "Enforce uniqueness through the nullifier, never through a hash or identity of the proof bytes.",
            ),
            format!(
                "original proof {}\naccepted alternate proof {}",
                hex(&proved.proof),
                hex(&replay.proof)
            ),
            seed,
        ));
    }
    Ok(out)
}

fn invalid_proof(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    out.checks
        .push(CheckRecord::executed(CHECK_INVALID_PROOF, &["FR-05"]));
    let mut accepted: Vec<String> = Vec::new();
    for variant in [
        "last byte flipped",
        "all zero bytes",
        "empty proof",
        "truncated by one byte",
    ] {
        let s = Scenario::new(new_pool, factory);
        let (recipient, proved) = s.note(1, BASE_AMOUNT)?;
        s.pool.deposit_root(&proved.root);
        let mut w = Scenario::withdrawal(&proved, recipient.id, BASE_AMOUNT);
        match variant {
            "last byte flipped" => {
                if let Some(last) = w.proof.last_mut() {
                    *last ^= 0x01;
                }
            }
            "all zero bytes" => w.proof.fill(0),
            "empty proof" => w.proof.clear(),
            _ => {
                w.proof.pop();
            }
        }
        if s.pool.withdraw(&w).is_accepted() {
            accepted.push(variant.to_owned());
        }
    }
    if !accepted.is_empty() {
        out.findings.push(violation(
            RULE_POOL_INVALID_PROOF,
            VulnClass::UnboundProof,
            Severity::Critical,
            (
                "The pool accepted an invalid proof",
                "A withdrawal with a corrupted proof was accepted, so the proof is not enforced. This usually means the verification result is ignored or the verifier is not called.",
                "Call the verifier and return an error unless it returns true.",
            ),
            format!("accepted variants: {}", accepted.join(", ")),
            seed,
        ));
    }
    Ok(())
}

fn nonpositive_amount(
    out: &mut CampaignOutput,
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    seed: u64,
) -> Result<()> {
    let mut accepted: Vec<String> = Vec::new();
    let mut tried = 0usize;
    for amount in [0i128, -1] {
        let s = Scenario::new(new_pool, factory);
        let recipient = s.pool.recipient(1);
        let Ok(proved) = factory.prove(NOTE, &recipient, amount) else {
            continue;
        };
        tried += 1;
        s.pool.deposit_root(&proved.root);
        let before = s.pool.balance(recipient.id);
        let outcome = s
            .pool
            .withdraw(&Scenario::withdrawal(&proved, recipient.id, amount));
        if outcome.is_accepted() {
            accepted.push(format!(
                "amount {amount} accepted (balance before {before:?})"
            ));
        }
    }
    if tried == 0 {
        out.checks.push(CheckRecord::unsupported(
            CHECK_NONPOSITIVE_AMOUNT,
            &["FR-06"],
            "the proof factory cannot produce proofs for zero or negative amounts",
        )?);
        return Ok(());
    }
    out.checks
        .push(CheckRecord::executed(CHECK_NONPOSITIVE_AMOUNT, &["FR-06"]));
    if !accepted.is_empty() {
        out.findings.push(violation(
            RULE_NONPOSITIVE_AMOUNT,
            VulnClass::PublicInputRange,
            Severity::High,
            (
                "A withdrawal with a zero or negative amount was accepted",
                "The pool accepted a non-positive amount. A negative amount can reduce a balance instead of paying out, and a zero amount can be used to burn nullifiers or spam state.",
                "Require the amount to be strictly positive before verifying or recording anything.",
            ),
            accepted.join("\n"),
            seed,
        ));
    }
    Ok(())
}
