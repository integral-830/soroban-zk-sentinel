use soroban_zk_sentinel_corpus::{Variant, cases, run_case};

fn assert_case(id: &str) {
    let case = cases().unwrap().into_iter().find(|c| c.id == id).unwrap();
    let vulnerable = run_case(id, Variant::Vulnerable).unwrap();
    let found = vulnerable.rule_ids();
    for rule in &case.detecting_rules {
        assert!(
            found.contains(&rule.as_str()),
            "{id}: expected {rule}, found {found:?}"
        );
    }
    let fixed = run_case(id, Variant::Fixed).unwrap();
    assert!(
        fixed.findings.is_empty(),
        "{id}: fixed variant has findings {:?}",
        fixed
            .findings
            .iter()
            .map(|f| (&f.rule_id, &f.evidence))
            .collect::<Vec<_>>()
    );
}

#[test]
fn kit_detects_accept_all() {
    assert_case("ZKS-C001");
}

#[test]
fn kit_detects_ignores_inputs() {
    assert_case("ZKS-C002");
}

#[test]
fn kit_detects_noncanonical() {
    assert_case("ZKS-C003");
}

#[test]
fn kit_detects_trailing_bytes() {
    assert_case("ZKS-C004");
}

#[test]
fn kit_detects_extra_inputs() {
    assert_case("ZKS-C005");
}

#[test]
fn kit_detects_panics_short_proof() {
    assert_case("ZKS-C006");
}

#[test]
fn kit_detects_panics_missing_input() {
    assert_case("ZKS-C007");
}

#[test]
fn kit_detects_wrong_vk() {
    assert_case("ZKS-C008");
}

#[test]
fn unknown_cases_are_errors() {
    assert!(run_case("ZKS-C999", Variant::Fixed).is_err());
}
