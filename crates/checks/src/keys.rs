use soroban_sdk::{Address, Env, Symbol};
use soroban_zk_sentinel_core::adapter::{AdapterError, ProofAdapter};
use soroban_zk_sentinel_core::{
    CheckRecord, Confidence, Error, Finding, FindingClass, Result, Severity, VulnClass,
};

use crate::campaign::CampaignOutput;
use crate::target::is_valid_function_name;

pub const CHECK_VK_CONSISTENCY: &str = "verifying-key-consistency";
pub const CHECK_VK_UNCONSTRAINED: &str = "verifying-key-unconstrained-inputs";
pub const RULE_VK_MISMATCH: &str = "ZKS-VK-MISMATCH";
pub const RULE_VK_UNCONSTRAINED: &str = "ZKS-VK-UNCONSTRAINED-INPUT";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn query_fingerprint(env: &Env, contract: &Address, function: &str) -> Result<Option<String>> {
    if !is_valid_function_name(function) {
        return Err(Error::InvalidTarget(format!(
            "\"{function}\" is not a valid Soroban function name"
        )));
    }
    let symbol = Symbol::new(env, function);
    let args = soroban_sdk::Vec::<soroban_sdk::Val>::new(env);
    Ok(
        match env.try_invoke_contract::<soroban_sdk::BytesN<32>, soroban_sdk::Error>(
            contract, &symbol, args,
        ) {
            Ok(Ok(bytes)) => Some(hex(&bytes.to_array())),
            _ => None,
        },
    )
}

pub fn check_verifying_key(
    adapter: &dyn ProofAdapter,
    artifact_vk: &[u8],
    artifact_name: &str,
    deployed_fingerprint: Option<&str>,
) -> Result<CampaignOutput> {
    let mut out = CampaignOutput::default();

    match adapter.vk_fingerprint(artifact_vk) {
        Ok(expected) => {
            out.stats
                .insert("vk_artifact_fingerprint".to_owned(), expected.clone());
            match deployed_fingerprint {
                None => out.checks.push(CheckRecord::unsupported(
                    CHECK_VK_CONSISTENCY,
                    &["FR-15"],
                    "the target did not report a deployed verifying-key fingerprint",
                )?),
                Some(deployed) => {
                    out.checks
                        .push(CheckRecord::executed(CHECK_VK_CONSISTENCY, &["FR-15"]));
                    out.stats
                        .insert("vk_deployed_fingerprint".to_owned(), deployed.to_owned());
                    if !deployed.eq_ignore_ascii_case(&expected) {
                        out.findings.push(
                            Finding::new(
                                RULE_VK_MISMATCH,
                                FindingClass::ConfirmedRuntimeViolation,
                                Severity::Critical,
                                Confidence::High,
                                "Deployed verifying key differs from the circuit artifact",
                                "The fingerprint of the verifying key used by the deployed verifier does not match the fingerprint of the verifying key built from the circuit artifacts. Proofs from the intended circuit will not verify, or a different circuit is being checked.",
                            )
                            .with_requirements(VulnClass::KeyMismatch.requirements())
                            .with_vulnerability_class(VulnClass::KeyMismatch.slug())
                            .with_evidence(format!(
                                "expected {expected} (from {artifact_name})\ndeployed {deployed}"
                            ))
                            .with_fix_hint("Redeploy the verifier with the verifying key generated from the audited circuit artifacts and pin its fingerprint in the application contract."),
                        );
                    }
                }
            }
        }
        Err(AdapterError::Malformed(reason)) => {
            return Err(Error::InvalidFixture(format!(
                "verifying key {artifact_name} does not parse: {reason}"
            )));
        }
        Err(AdapterError::Unsupported(reason)) => {
            out.checks.push(CheckRecord::unsupported(
                CHECK_VK_CONSISTENCY,
                &["FR-15"],
                reason,
            )?);
        }
    }

    match adapter.unconstrained_public_inputs(artifact_vk) {
        Ok(indices) => {
            out.checks
                .push(CheckRecord::executed(CHECK_VK_UNCONSTRAINED, &["FR-22"]));
            for index in indices {
                out.findings.push(
                    Finding::new(
                        RULE_VK_UNCONSTRAINED,
                        FindingClass::StaticWarning,
                        Severity::High,
                        Confidence::High,
                        format!("Public input {index} is unconstrained in the verifying key"),
                        "The verifying key has a point at infinity for this public input, so the input does not influence the pairing equation. A proof stays valid when this value is changed.",
                    )
                    .with_requirements(VulnClass::UnusedPublicInput.requirements())
                    .with_vulnerability_class(VulnClass::UnusedPublicInput.slug())
                    .with_evidence(format!("IC[{}] of {artifact_name} is the point at infinity", index + 1))
                    .with_fix_hint("Constrain the input in the circuit (for example with a dummy constraint that uses it) and regenerate the keys."),
                );
            }
        }
        Err(AdapterError::Unsupported(reason)) => {
            out.checks.push(CheckRecord::unsupported(
                CHECK_VK_UNCONSTRAINED,
                &["FR-22"],
                reason,
            )?);
        }
        Err(AdapterError::Malformed(reason)) => {
            return Err(Error::InvalidFixture(format!(
                "verifying key {artifact_name} does not parse: {reason}"
            )));
        }
    }
    Ok(out)
}
