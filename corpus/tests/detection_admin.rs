use soroban_zk_sentinel_corpus::{Variant, run_case};

#[test]
fn kit_detects_missing_auth() {
    let vulnerable = run_case("ZKS-C020", Variant::Vulnerable).unwrap();
    assert_eq!(vulnerable.rule_ids(), vec!["ZKS-LINT-MISSING-AUTH"]);
    let location = vulnerable.findings[0].location.as_ref().unwrap();
    assert_eq!(location.file, "corpus/src/key_registry_vulnerable.rs");
    assert!(location.line.unwrap() > 1);
    let fixed = run_case("ZKS-C020", Variant::Fixed).unwrap();
    assert!(fixed.findings.is_empty(), "{:?}", fixed.findings);
}
