use std::path::PathBuf;

use soroban_zk_sentinel_lint::{AnalyzeOptions, DetectionKind, analyze_crate, analyze_source};

fn kinds(path: &str, source: &str) -> Vec<DetectionKind> {
    let mut kinds: Vec<_> = analyze_source(path, source)
        .unwrap()
        .detections
        .into_iter()
        .map(|d| d.kind)
        .collect();
    kinds.dedup();
    kinds
}

#[test]
fn sample_one_the_reference_verifier_is_detected() {
    let source = include_str!("../../../reference/src/verifier.rs");
    let found = kinds("verifier.rs", source);
    for kind in [
        DetectionKind::ContractImpl,
        DetectionKind::VerifierEntrypoint,
        DetectionKind::PairingCheck,
        DetectionKind::Bn254Usage,
    ] {
        assert!(found.contains(&kind), "missing {kind:?}");
    }
}

#[test]
fn sample_two_the_reference_pool_calls_a_verifier_through_its_client() {
    let source = include_str!("../../../reference/src/pool.rs");
    let analysis = analyze_source("pool.rs", source).unwrap();
    let call = analysis
        .detections
        .iter()
        .find(|d| d.kind == DetectionKind::VerifierCall && d.name == "verify")
        .expect("verify call not detected");
    assert!(call.line > 1);
    assert!(
        analysis
            .detections
            .iter()
            .any(|d| d.kind == DetectionKind::ContractImpl)
    );
    assert!(
        !analysis
            .detections
            .iter()
            .any(|d| d.kind == DetectionKind::PairingCheck)
    );
}

#[test]
fn sample_three_a_third_party_style_verifier_with_different_naming_is_detected() {
    let source = include_str!("data/sample_groth16.rs");
    let analysis = analyze_source("sample_groth16.rs", source).unwrap();
    let names: Vec<_> = analysis
        .detections
        .iter()
        .filter(|d| d.kind == DetectionKind::VerifierEntrypoint)
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(names, vec!["verify_proof"]);
    assert!(
        analysis
            .detections
            .iter()
            .any(|d| d.kind == DetectionKind::PairingCheck)
    );
    assert!(
        analysis.findings.is_empty(),
        "{:?}",
        analysis
            .findings
            .iter()
            .map(|f| &f.title)
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_real_reference_crate_has_no_false_positives() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../reference");
    let analysis = analyze_crate(&root, &AnalyzeOptions::default()).unwrap();
    assert!(analysis.files_scanned >= 3);
    assert!(analysis.skipped.is_empty());
    assert!(
        analysis.findings.is_empty(),
        "{:?}",
        analysis
            .findings
            .iter()
            .map(|f| (&f.rule_id, &f.location))
            .collect::<Vec<_>>()
    );
    assert!(
        analysis
            .detections
            .iter()
            .any(|d| d.kind == DetectionKind::PairingCheck)
    );
}
