use soroban_sdk::{Bytes, Env};
use soroban_zk_sentinel_checks::keys::{
    CHECK_VK_CONSISTENCY, CHECK_VK_UNCONSTRAINED, RULE_VK_MISMATCH, RULE_VK_UNCONSTRAINED,
};
use soroban_zk_sentinel_checks::{check_verifying_key, query_fingerprint};
use soroban_zk_sentinel_core::adapter::{
    AdapterError, ElementKind, MutationKind, ProofAdapter, ProofElement,
};
use soroban_zk_sentinel_core::rng::SplitMix64;
use soroban_zk_sentinel_core::{Backend, CheckStatus, Error, FindingClass, Severity};
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;
use soroban_zk_sentinel_groth16_bn254::prover::{INPUT_AMOUNT, ToyWithdrawSetup};
use soroban_zk_sentinel_reference::Verifier;

fn vk(seed: u64) -> Vec<u8> {
    ToyWithdrawSetup::new(seed).unwrap().vk_bytes
}

fn status(out: &soroban_zk_sentinel_checks::CampaignOutput, id: &str) -> CheckStatus {
    out.checks.iter().find(|c| c.check_id == id).unwrap().status
}

#[test]
fn fingerprints_are_deterministic_and_distinguish_keys() {
    let a = Groth16Bn254Adapter.vk_fingerprint(&vk(1)).unwrap();
    assert_eq!(a, Groth16Bn254Adapter.vk_fingerprint(&vk(1)).unwrap());
    assert_ne!(a, Groth16Bn254Adapter.vk_fingerprint(&vk(2)).unwrap());
    assert_eq!(a.len(), 64);
    assert!(Groth16Bn254Adapter.vk_fingerprint(&[1, 2, 3]).is_err());
}

#[test]
fn the_adapter_fingerprint_equals_the_one_computed_inside_the_reference_contract() {
    let key = vk(1);
    let env = Env::default();
    let address = env.register(Verifier, (Bytes::from_slice(&env, &key),));
    let deployed = query_fingerprint(&env, &address, "vk_fingerprint").unwrap();
    assert_eq!(
        deployed,
        Some(Groth16Bn254Adapter.vk_fingerprint(&key).unwrap())
    );
}

#[test]
fn query_fingerprint_validates_names_and_tolerates_missing_functions() {
    let env = Env::default();
    let address = env.register(Verifier, (Bytes::from_slice(&env, &vk(1)),));
    assert!(matches!(
        query_fingerprint(&env, &address, "bad name"),
        Err(Error::InvalidTarget(_))
    ));
    assert_eq!(
        query_fingerprint(&env, &address, "no_such_function").unwrap(),
        None
    );
}

#[test]
fn a_matching_deployed_key_produces_no_findings() {
    let key = vk(1);
    let fingerprint = Groth16Bn254Adapter.vk_fingerprint(&key).unwrap();
    let out =
        check_verifying_key(&Groth16Bn254Adapter, &key, "vk.bin", Some(&fingerprint)).unwrap();
    assert!(out.findings.is_empty());
    assert_eq!(status(&out, CHECK_VK_CONSISTENCY), CheckStatus::Executed);
    assert_eq!(status(&out, CHECK_VK_UNCONSTRAINED), CheckStatus::Executed);
}

#[test]
fn a_different_deployed_key_is_a_critical_mismatch_with_both_fingerprints() {
    let artifact = vk(1);
    let other = Groth16Bn254Adapter.vk_fingerprint(&vk(2)).unwrap();
    let expected = Groth16Bn254Adapter.vk_fingerprint(&artifact).unwrap();
    let out = check_verifying_key(&Groth16Bn254Adapter, &artifact, "vk.bin", Some(&other)).unwrap();
    assert_eq!(out.findings.len(), 1);
    let finding = &out.findings[0];
    assert_eq!(finding.rule_id, RULE_VK_MISMATCH);
    assert_eq!(finding.severity, Severity::Critical);
    assert_eq!(finding.class, FindingClass::ConfirmedRuntimeViolation);
    assert_eq!(finding.vulnerability_class.as_deref(), Some("key_mismatch"));
    let evidence = finding.evidence.as_deref().unwrap();
    assert!(evidence.contains(&expected) && evidence.contains(&other));
}

#[test]
fn an_unreported_deployed_fingerprint_is_recorded_as_unsupported() {
    let out = check_verifying_key(&Groth16Bn254Adapter, &vk(1), "vk.bin", None).unwrap();
    assert!(out.findings.is_empty());
    assert_eq!(status(&out, CHECK_VK_CONSISTENCY), CheckStatus::Unsupported);
}

#[test]
fn comparison_is_case_insensitive() {
    let key = vk(1);
    let upper = Groth16Bn254Adapter
        .vk_fingerprint(&key)
        .unwrap()
        .to_uppercase();
    let out = check_verifying_key(&Groth16Bn254Adapter, &key, "vk.bin", Some(&upper)).unwrap();
    assert!(out.findings.is_empty());
}

#[test]
fn infinity_ic_points_are_reported_as_static_warnings() {
    let mut key = vk(1);
    let start = 448 + 64 * (INPUT_AMOUNT + 1);
    key[start..start + 64].fill(0);
    let out = check_verifying_key(&Groth16Bn254Adapter, &key, "vk.bin", None).unwrap();
    let finding = out
        .findings
        .iter()
        .find(|f| f.rule_id == RULE_VK_UNCONSTRAINED)
        .unwrap();
    assert_eq!(finding.class, FindingClass::StaticWarning);
    assert!(finding.title.contains(&INPUT_AMOUNT.to_string()));
    assert!(finding.requirements.contains(&"FR-22".to_owned()));
}

#[test]
fn malformed_keys_are_errors_not_findings() {
    let result = check_verifying_key(&Groth16Bn254Adapter, &[0u8; 10], "vk.bin", None);
    assert!(matches!(result, Err(Error::InvalidFixture(_))));
}

struct Bare;

impl ProofAdapter for Bare {
    fn backend(&self) -> Backend {
        Backend::UltraHonk
    }
    fn proof_layout(&self) -> Vec<ProofElement> {
        Vec::new()
    }
    fn validate_proof_encoding(&self, _: &[u8]) -> Result<(), AdapterError> {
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
fn adapters_without_key_support_yield_unsupported_records_not_silence() {
    let out = check_verifying_key(&Bare, &[1, 2, 3], "vk.bin", Some("abcd")).unwrap();
    assert!(out.findings.is_empty());
    assert_eq!(status(&out, CHECK_VK_CONSISTENCY), CheckStatus::Unsupported);
    assert_eq!(
        status(&out, CHECK_VK_UNCONSTRAINED),
        CheckStatus::Unsupported
    );
}
