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
fn kit_detects_reuse() {
    assert_case("ZKS-C009");
}

#[test]
fn kit_detects_alias() {
    assert_case("ZKS-C010");
}

#[test]
fn kit_detects_unknown_root() {
    assert_case("ZKS-C011");
}

#[test]
fn kit_detects_stale_root() {
    assert_case("ZKS-C012");
}

#[test]
fn kit_detects_unbound_recipient() {
    assert_case("ZKS-C013");
}

#[test]
fn kit_detects_unbound_amount() {
    assert_case("ZKS-C014");
}

#[test]
fn kit_detects_burned_nullifier() {
    assert_case("ZKS-C015");
}

#[test]
fn kit_detects_payout_swallowed() {
    assert_case("ZKS-C016");
}

#[test]
fn kit_detects_malleable_replay() {
    assert_case("ZKS-C017");
}

#[test]
fn kit_detects_ignored_verifier() {
    assert_case("ZKS-C018");
}

#[test]
fn kit_detects_nonpositive_amount() {
    assert_case("ZKS-C019");
}
