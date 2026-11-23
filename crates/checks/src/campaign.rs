use std::collections::BTreeMap;

use soroban_zk_sentinel_core::adapter::{
    InputMutationKind, MutationKind, ProofAdapter, plan_proof_mutations,
    plan_public_input_mutations,
};
use soroban_zk_sentinel_core::{
    Backend, CheckRecord, Confidence, Error, Finding, FindingClass, Reproduction, Result, Severity,
    VulnClass,
};

use crate::target::{Outcome, VerifierTarget};

pub const CHECK_BASELINE: &str = "valid-proof-baseline";
pub const CHECK_PROOF_MUTATION: &str = "proof-mutation";
pub const CHECK_INPUT_MUTATION: &str = "public-input-mutation";
pub const CHECK_INPUT_BOUNDARIES: &str = "public-input-field-boundaries";

pub const RULE_BASELINE_REJECTED: &str = "ZKS-BASELINE-REJECTED";
pub const RULE_PROOF_MUTATION_ACCEPTED: &str = "ZKS-PROOF-MUTATION-ACCEPTED";
pub const RULE_INPUT_MUTATION_ACCEPTED: &str = "ZKS-INPUT-MUTATION-ACCEPTED";
pub const RULE_INPUT_NONCANONICAL_ACCEPTED: &str = "ZKS-INPUT-NONCANONICAL-ACCEPTED";
pub const RULE_VERIFIER_PANIC: &str = "ZKS-VERIFIER-PANIC";

const MAX_EXAMPLES: usize = 3;

#[derive(Debug, Clone)]
pub struct ValidFixture {
    pub backend: Backend,
    pub proof: Vec<u8>,
    pub public_inputs: Vec<Vec<u8>>,
    pub vk_fingerprint: Option<String>,
    pub protocol: String,
    pub source: String,
}

#[derive(Debug, Clone, Copy)]
pub struct CampaignConfig {
    pub seed: u64,
    pub max_mutations: usize,
}

#[derive(Debug, Default)]
pub struct CampaignOutput {
    pub checks: Vec<CheckRecord>,
    pub findings: Vec<Finding>,
    pub stats: BTreeMap<String, String>,
}

pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn input_kind_class(kind: InputMutationKind) -> VulnClass {
    if kind.is_non_canonical() {
        VulnClass::PublicInputRange
    } else {
        VulnClass::UnusedPublicInput
    }
}

struct Hit {
    description: String,
    input_hex: String,
    outcome: Outcome,
}

fn summarize(hits: &[Hit]) -> String {
    let mut text = format!("{} mutation(s) matched.", hits.len());
    for hit in hits.iter().take(MAX_EXAMPLES) {
        text.push_str(&format!(
            "\n- {}: {}",
            hit.description,
            hit.outcome.describe()
        ));
    }
    if hits.len() > MAX_EXAMPLES {
        text.push_str(&format!("\n- ... and {} more", hits.len() - MAX_EXAMPLES));
    }
    text
}

fn reproduction(seed: u64, hits: &[Hit]) -> Reproduction {
    Reproduction {
        seed: Some(seed),
        input_hex: hits.first().map(|h| h.input_hex.clone()),
        command: None,
    }
}

pub fn run_verifier_campaign(
    adapter: &dyn ProofAdapter,
    target: &dyn VerifierTarget,
    fixture: &ValidFixture,
    config: CampaignConfig,
) -> Result<CampaignOutput> {
    if fixture.backend != adapter.backend() {
        return Err(Error::InvalidFixture(format!(
            "fixture backend {} does not match adapter backend {}",
            fixture.backend.as_str(),
            adapter.backend().as_str()
        )));
    }
    adapter
        .validate_proof_encoding(&fixture.proof)
        .map_err(|e| Error::InvalidFixture(format!("valid fixture does not parse: {e}")))?;

    let mut out = CampaignOutput::default();
    out.stats
        .insert("fixture_source".to_owned(), fixture.source.clone());
    out.stats
        .insert("fixture_protocol".to_owned(), fixture.protocol.clone());
    out.stats.insert(
        "fixture_public_inputs".to_owned(),
        fixture.public_inputs.len().to_string(),
    );
    if let Some(fp) = &fixture.vk_fingerprint {
        out.stats
            .insert("fixture_vk_fingerprint".to_owned(), fp.clone());
    }

    let baseline = target.verify(&fixture.proof, &fixture.public_inputs);
    out.checks
        .push(CheckRecord::executed(CHECK_BASELINE, &["FR-04"]));
    if !baseline.is_accepted() {
        out.findings.push(
            Finding::new(
                RULE_BASELINE_REJECTED,
                FindingClass::ConfirmedRuntimeViolation,
                Severity::High,
                Confidence::High,
                "Known-valid proof was not accepted",
                "The verifier did not accept the valid proof fixture, so mutation results would not be meaningful. The fixture, verifying key, public-input encoding, or verifier may be inconsistent.",
            )
            .with_requirements(&["FR-04"])
            .with_evidence(format!("baseline outcome: {}", baseline.describe()))
            .with_reproduction(Reproduction {
                seed: None,
                input_hex: Some(hex(&fixture.proof)),
                command: None,
            }),
        );
        let reason = "the valid-proof baseline was not accepted".to_owned();
        out.checks.push(CheckRecord::skipped(
            CHECK_PROOF_MUTATION,
            &["FR-05"],
            reason.clone(),
        )?);
        out.checks.push(CheckRecord::skipped(
            CHECK_INPUT_MUTATION,
            &["FR-06"],
            reason,
        )?);
        return Ok(out);
    }

    let proof_plan =
        plan_proof_mutations(adapter, &fixture.proof, config.seed, config.max_mutations);
    out.stats.insert(
        "proof_mutations_run".to_owned(),
        proof_plan.len().to_string(),
    );
    let mut accepted: BTreeMap<MutationKind, Vec<Hit>> = BTreeMap::new();
    let mut panics: Vec<Hit> = Vec::new();
    for mutation in &proof_plan {
        let outcome = target.verify(&mutation.bytes, &fixture.public_inputs);
        let hit = Hit {
            description: mutation.description.clone(),
            input_hex: hex(&mutation.bytes),
            outcome: outcome.clone(),
        };
        match outcome {
            Outcome::Accepted => accepted.entry(mutation.kind).or_default().push(hit),
            Outcome::Panicked(_) => panics.push(hit),
            _ => {}
        }
    }
    out.checks
        .push(CheckRecord::executed(CHECK_PROOF_MUTATION, &["FR-05"]));
    for (kind, hits) in &accepted {
        out.findings.push(
            Finding::new(
                RULE_PROOF_MUTATION_ACCEPTED,
                FindingClass::ConfirmedRuntimeViolation,
                Severity::Critical,
                Confidence::High,
                format!("Verifier accepted a mutated proof ({})", kind.name()),
                "A proof that differs from the valid fixture was accepted for the same public inputs. The verifier does not fully validate or check the proof.",
            )
            .with_requirements(&["FR-05"])
            .with_vulnerability_class(VulnClass::MalformedCurveData.slug())
            .with_evidence(summarize(hits))
            .with_reproduction(reproduction(config.seed, hits))
            .with_fix_hint("Validate proof length, encodings, curve and subgroup membership, and require the pairing check to succeed before accepting."),
        );
    }
    if !panics.is_empty() {
        out.findings.push(
            Finding::new(
                RULE_VERIFIER_PANIC,
                FindingClass::HeuristicSuspicion,
                Severity::Low,
                Confidence::Medium,
                "Verifier aborts with an untyped panic on malformed proof data",
                "Malformed attacker-controlled proof bytes made the contract abort with a panic instead of returning a typed error.",
            )
            .with_requirements(&["FR-05"])
            .with_evidence(summarize(&panics))
            .with_reproduction(reproduction(config.seed, &panics))
            .with_fix_hint("Return a contracterror for malformed input instead of calling unwrap, expect, or panic."),
        );
    }

    let (input_plan, unsupported) =
        plan_public_input_mutations(adapter, &fixture.public_inputs, config.max_mutations);
    out.stats.insert(
        "input_mutations_run".to_owned(),
        input_plan.len().to_string(),
    );
    let mut accepted_inputs: BTreeMap<InputMutationKind, Vec<Hit>> = BTreeMap::new();
    let mut input_panics: Vec<Hit> = Vec::new();
    let mut type_check_aborts = 0usize;
    for mutation in &input_plan {
        let outcome = target.verify(&fixture.proof, &mutation.inputs);
        let hit = Hit {
            description: mutation.description.clone(),
            input_hex: mutation
                .inputs
                .iter()
                .map(|i| hex(i))
                .collect::<Vec<_>>()
                .join(","),
            outcome: outcome.clone(),
        };
        match outcome {
            Outcome::Accepted => accepted_inputs.entry(mutation.kind).or_default().push(hit),
            Outcome::Panicked(_)
                if matches!(
                    mutation.kind,
                    InputMutationKind::ShortElement | InputMutationKind::LongElement
                ) =>
            {
                type_check_aborts += 1;
            }
            Outcome::Panicked(_) => input_panics.push(hit),
            _ => {}
        }
    }
    out.checks
        .push(CheckRecord::executed(CHECK_INPUT_MUTATION, &["FR-06"]));
    out.stats.insert(
        "input_wrong_length_type_check_aborts".to_owned(),
        type_check_aborts.to_string(),
    );
    for (kind, hits) in &accepted_inputs {
        let (rule, severity, title, requirements): (&str, Severity, String, &[&str]) =
            if kind.is_non_canonical() {
                (
                    RULE_INPUT_NONCANONICAL_ACCEPTED,
                    Severity::High,
                    format!(
                        "Verifier accepted a non-canonical public input ({})",
                        kind.name()
                    ),
                    &["FR-06", "FR-12"],
                )
            } else {
                (
                    RULE_INPUT_MUTATION_ACCEPTED,
                    Severity::Critical,
                    format!("Verifier accepted altered public inputs ({})", kind.name()),
                    &["FR-06"],
                )
            };
        out.findings.push(
            Finding::new(
                rule,
                FindingClass::ConfirmedRuntimeViolation,
                severity,
                Confidence::High,
                title,
                "The verifier accepted the valid proof with public inputs that differ from the ones it was generated for, or that are not canonical field encodings. Alternate encodings can alias a valid value and bypass uniqueness checks.",
            )
            .with_requirements(requirements)
            .with_vulnerability_class(input_kind_class(*kind).slug())
            .with_evidence(summarize(hits))
            .with_reproduction(reproduction(config.seed, hits))
            .with_fix_hint("Reject public inputs that are not exactly the expected number of canonical, fully reduced field elements, and bind every declared input in the circuit."),
        );
    }
    if !input_panics.is_empty() {
        out.findings.push(
            Finding::new(
                RULE_VERIFIER_PANIC,
                FindingClass::HeuristicSuspicion,
                Severity::Low,
                Confidence::Medium,
                "Verifier aborts with an untyped panic on malformed public inputs",
                "Malformed attacker-controlled public inputs made the contract abort with a panic instead of returning a typed error.",
            )
            .with_requirements(&["FR-06"])
            .with_evidence(summarize(&input_panics))
            .with_reproduction(reproduction(config.seed, &input_panics))
            .with_fix_hint("Return a contracterror for malformed input instead of calling unwrap, expect, or panic."),
        );
    }
    if !unsupported.is_empty() {
        let reasons: Vec<String> = unsupported
            .iter()
            .map(|(kind, why)| format!("{}: {why}", kind.name()))
            .collect();
        out.checks.push(CheckRecord::unsupported(
            CHECK_INPUT_BOUNDARIES,
            &["FR-06"],
            reasons.join("; "),
        )?);
    }
    Ok(out)
}
