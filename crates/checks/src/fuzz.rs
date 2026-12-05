use std::time::{Duration, Instant};

use soroban_zk_sentinel_core::rng::SplitMix64;
use soroban_zk_sentinel_core::{
    CheckRecord, Confidence, Error, Finding, FindingClass, Reproduction, Result, Severity,
    VulnClass,
};

use crate::campaign::{CampaignOutput, ValidFixture, hex};
use crate::target::{Outcome, VerifierTarget};

pub const CHECK_FUZZ: &str = "bounded-random-fuzzing";
pub const RULE_FUZZ_ACCEPTED: &str = "ZKS-FUZZ-ACCEPTED-MUTATION";
pub const MAX_FUZZ_INPUT: usize = 4096;
pub const MAX_FUZZ_ITERATIONS: u64 = 1_000_000;
pub const MAX_FUZZ_SECONDS: u64 = 3600;
const MAX_EXAMPLES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FuzzVerdict {
    Rejected,
    Panicked,
    ExpectedAcceptance,
    UnexpectedAcceptance,
}

#[derive(Debug, Clone, Copy)]
pub struct FuzzConfig {
    pub seed: u64,
    pub iterations: u64,
    pub max_seconds: Option<u64>,
}

pub fn derive_case(fixture: &ValidFixture, data: &[u8]) -> (Vec<u8>, Vec<Vec<u8>>) {
    let mut proof = fixture.proof.clone();
    let mut inputs = fixture.public_inputs.clone();
    let data = &data[..data.len().min(MAX_FUZZ_INPUT)];
    let Some((&selector, rest)) = data.split_first() else {
        return (proof, inputs);
    };
    let byte = |i: usize| rest.get(i).copied().unwrap_or(0) as usize;
    match selector % 5 {
        0 => {
            if !proof.is_empty() {
                for chunk in rest.chunks(3).take(16) {
                    let offset = ((chunk[0] as usize) << 8
                        | chunk.get(1).copied().unwrap_or(0) as usize)
                        % proof.len();
                    proof[offset] ^= 1 << (chunk.get(2).copied().unwrap_or(0) % 8);
                }
            }
        }
        1 => {
            if !proof.is_empty() {
                let start = (byte(0) << 8 | byte(1)) % proof.len();
                let length = (byte(2) % 64 + 1).min(proof.len() - start);
                for i in 0..length {
                    proof[start + i] = rest.get(3 + i % rest.len().max(1)).copied().unwrap_or(0);
                }
            }
        }
        2 => {
            let length = (byte(0) << 8 | byte(1)) % (2 * proof.len() + 1);
            proof = (0..length)
                .map(|i| rest.get(2 + i % rest.len().max(1)).copied().unwrap_or(0))
                .collect();
        }
        3 => {
            if !inputs.is_empty() {
                let index = byte(0) % inputs.len();
                let length = byte(1) % 40;
                inputs[index] = (0..length)
                    .map(|i| rest.get(2 + i % rest.len().max(1)).copied().unwrap_or(0))
                    .collect();
            }
        }
        _ => match byte(0) % 3 {
            0 => {
                inputs.pop();
            }
            1 => {
                if let Some(first) = inputs.first().cloned() {
                    inputs.push(first);
                }
            }
            _ => inputs.push(vec![byte(1) as u8; 32]),
        },
    }
    (proof, inputs)
}

pub fn fuzz_one(target: &dyn VerifierTarget, fixture: &ValidFixture, data: &[u8]) -> FuzzVerdict {
    let (proof, inputs) = derive_case(fixture, data);
    let unchanged = proof == fixture.proof && inputs == fixture.public_inputs;
    match target.verify(&proof, &inputs) {
        Outcome::Accepted if unchanged => FuzzVerdict::ExpectedAcceptance,
        Outcome::Accepted => FuzzVerdict::UnexpectedAcceptance,
        Outcome::Panicked(_) => FuzzVerdict::Panicked,
        _ => FuzzVerdict::Rejected,
    }
}

pub fn run_fuzz(
    target: &dyn VerifierTarget,
    fixture: &ValidFixture,
    config: FuzzConfig,
) -> Result<CampaignOutput> {
    if config.iterations == 0 || config.iterations > MAX_FUZZ_ITERATIONS {
        return Err(Error::InvalidTarget(format!(
            "fuzz iterations must be between 1 and {MAX_FUZZ_ITERATIONS}"
        )));
    }
    if config
        .max_seconds
        .is_some_and(|s| s == 0 || s > MAX_FUZZ_SECONDS)
    {
        return Err(Error::InvalidTarget(format!(
            "fuzz seconds must be between 1 and {MAX_FUZZ_SECONDS}"
        )));
    }
    let mut out = CampaignOutput::default();
    let baseline = target.verify(&fixture.proof, &fixture.public_inputs);
    if !baseline.is_accepted() {
        out.checks.push(CheckRecord::skipped(
            CHECK_FUZZ,
            &["FR-08"],
            "the valid-proof baseline was not accepted",
        )?);
        return Ok(out);
    }

    let deadline = config
        .max_seconds
        .map(|s| Instant::now() + Duration::from_secs(s));
    let mut rng = SplitMix64::new(config.seed);
    let (mut executed, mut rejected, mut panics, mut accepted_expected) = (0u64, 0u64, 0u64, 0u64);
    let mut type_check_aborts = 0u64;
    let mut unexpected: Vec<(Vec<u8>, String)> = Vec::new();
    let mut unexpected_count = 0u64;
    let mut panic_examples: Vec<String> = Vec::new();

    for _ in 0..config.iterations {
        if deadline.is_some_and(|d| Instant::now() >= d) {
            break;
        }
        let length = 1 + rng.below(64);
        let mut data = vec![0u8; length];
        rng.fill(&mut data);
        let (proof, inputs) = derive_case(fixture, &data);
        match fuzz_one(target, fixture, &data) {
            FuzzVerdict::Rejected => rejected += 1,
            FuzzVerdict::ExpectedAcceptance => accepted_expected += 1,
            FuzzVerdict::Panicked if inputs.iter().any(|input| input.len() != 32) => {
                type_check_aborts += 1;
            }
            FuzzVerdict::Panicked => {
                panics += 1;
                if panic_examples.len() < MAX_EXAMPLES {
                    panic_examples.push(format!("input {}", hex(&data)));
                }
            }
            FuzzVerdict::UnexpectedAcceptance => {
                unexpected_count += 1;
                if unexpected.len() < MAX_EXAMPLES {
                    let description = format!(
                        "proof {} bytes, {} public inputs",
                        proof.len(),
                        inputs.len()
                    );
                    unexpected.push((data.clone(), description));
                }
            }
        }
        executed += 1;
    }

    out.checks
        .push(CheckRecord::executed(CHECK_FUZZ, &["FR-08"]));
    out.stats
        .insert("fuzz_seed".to_owned(), config.seed.to_string());
    out.stats
        .insert("fuzz_executions".to_owned(), executed.to_string());
    out.stats
        .insert("fuzz_rejected".to_owned(), rejected.to_string());
    out.stats
        .insert("fuzz_untyped_panics".to_owned(), panics.to_string());
    out.stats.insert(
        "fuzz_wrong_length_input_type_check_aborts".to_owned(),
        type_check_aborts.to_string(),
    );
    out.stats.insert(
        "fuzz_unmutated_acceptances".to_owned(),
        accepted_expected.to_string(),
    );
    out.stats.insert(
        "fuzz_unexpected_acceptances".to_owned(),
        unexpected_count.to_string(),
    );
    out.stats.insert(
        "fuzz_mode".to_owned(),
        "seeded random mutation of the valid fixture; not coverage-guided".to_owned(),
    );

    if unexpected_count > 0 {
        let evidence = unexpected
            .iter()
            .map(|(data, description)| format!("fuzz input {}: {description}", hex(data)))
            .collect::<Vec<_>>()
            .join("\n");
        out.findings.push(
            Finding::new(
                RULE_FUZZ_ACCEPTED,
                FindingClass::ConfirmedRuntimeViolation,
                Severity::Critical,
                Confidence::High,
                "Fuzzing found a mutated input that the verifier accepted",
                format!("{unexpected_count} randomly mutated proof or public-input combination(s) were accepted although they differ from the valid fixture."),
            )
            .with_requirements(&["FR-08", "FR-05", "FR-06"])
            .with_vulnerability_class(VulnClass::MalformedCurveData.slug())
            .with_evidence(evidence)
            .with_reproduction(Reproduction {
                seed: Some(config.seed),
                input_hex: unexpected.first().map(|(d, _)| hex(d)),
                command: None,
            })
            .with_fix_hint("Validate every proof and public-input encoding and require the pairing check to succeed."),
        );
    }
    if panics > 0 {
        out.findings.push(
            Finding::new(
                crate::campaign::RULE_VERIFIER_PANIC,
                FindingClass::HeuristicSuspicion,
                Severity::Low,
                Confidence::Medium,
                "Fuzzing made the verifier abort with an untyped panic",
                format!("{panics} fuzz input(s) made the contract abort with a panic instead of a typed error."),
            )
            .with_requirements(&["FR-08"])
            .with_evidence(panic_examples.join("\n"))
            .with_reproduction(Reproduction { seed: Some(config.seed), input_hex: None, command: None })
            .with_fix_hint("Return a contracterror for malformed input instead of calling unwrap, expect, or panic."),
        );
    }
    Ok(out)
}
