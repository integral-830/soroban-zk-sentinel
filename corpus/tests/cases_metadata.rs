use std::collections::BTreeSet;

use soroban_zk_sentinel_checks::budget::RULE_BUDGET_EXCEEDED;
use soroban_zk_sentinel_checks::campaign::{
    RULE_BASELINE_REJECTED, RULE_INPUT_MUTATION_ACCEPTED, RULE_INPUT_NONCANONICAL_ACCEPTED,
    RULE_PROOF_MUTATION_ACCEPTED, RULE_VERIFIER_PANIC,
};
use soroban_zk_sentinel_checks::keys::{RULE_VK_MISMATCH, RULE_VK_UNCONSTRAINED};
use soroban_zk_sentinel_checks::pool::*;
use soroban_zk_sentinel_core::VulnClass;
use soroban_zk_sentinel_corpus::cases;
use soroban_zk_sentinel_lint::{
    RULE_MISSING_AUTH, RULE_PANIC_ON_INPUT, RULE_UNCHECKED_VERIFY, RULE_UNUSED_PUBLIC_INPUT,
};

const TEST_SOURCES: [&str; 6] = [
    include_str!("exploits_verifier.rs"),
    include_str!("detection_verifier.rs"),
    include_str!("exploits_pool.rs"),
    include_str!("detection_pool.rs"),
    include_str!("exploits_admin.rs"),
    include_str!("detection_admin.rs"),
];

fn known_rules() -> BTreeSet<&'static str> {
    [
        RULE_BASELINE_REJECTED,
        RULE_INPUT_MUTATION_ACCEPTED,
        RULE_INPUT_NONCANONICAL_ACCEPTED,
        RULE_PROOF_MUTATION_ACCEPTED,
        RULE_VERIFIER_PANIC,
        RULE_VK_MISMATCH,
        RULE_VK_UNCONSTRAINED,
        RULE_POOL_BASELINE_REJECTED,
        RULE_NULLIFIER_REUSE,
        RULE_NULLIFIER_ALIAS,
        RULE_ROOT_UNKNOWN,
        RULE_ROOT_STALE,
        RULE_ROOT_UNBOUNDED,
        RULE_UNBOUND_RECIPIENT,
        RULE_UNBOUND_AMOUNT,
        RULE_NULLIFIER_BURNED,
        RULE_MALLEABLE_REPLAY,
        RULE_POOL_INVALID_PROOF,
        RULE_NONPOSITIVE_AMOUNT,
        RULE_MISSING_AUTH,
        RULE_PANIC_ON_INPUT,
        RULE_UNCHECKED_VERIFY,
        RULE_UNUSED_PUBLIC_INPUT,
        RULE_BUDGET_EXCEEDED,
    ]
    .into_iter()
    .collect()
}

#[test]
fn ids_are_unique_sequential_and_well_formed() {
    let all = cases().unwrap();
    let ids: BTreeSet<_> = all.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids.len(), all.len(), "duplicate ids");
    for (i, case) in all.iter().enumerate() {
        assert_eq!(case.id, format!("ZKS-C{:03}", i + 1));
    }
    let slugs: BTreeSet<_> = all.iter().map(|c| c.slug.as_str()).collect();
    assert_eq!(slugs.len(), all.len(), "duplicate slugs");
}

#[test]
fn every_case_records_the_required_fields_with_valid_values() {
    let rules = known_rules();
    for case in cases().unwrap() {
        let id = &case.id;
        assert!(
            VulnClass::from_slug(&case.category).is_some(),
            "{id}: category {}",
            case.category
        );
        assert!(
            ["info", "low", "medium", "high", "critical"].contains(&case.severity.as_str()),
            "{id}"
        );
        assert!(
            ["low", "medium", "high"].contains(&case.confidence.as_str()),
            "{id}"
        );
        assert!(
            ["verifier", "pool", "admin"].contains(&case.layer.as_str()),
            "{id}"
        );
        assert_eq!(case.backend, "groth16-bn254", "{id}");
        for (name, value) in [
            ("title", &case.title),
            ("source", &case.source),
            ("root_cause", &case.root_cause),
            ("impact", &case.impact),
            ("preconditions", &case.preconditions),
            ("reproduction", &case.reproduction),
            ("vulnerable_behavior", &case.vulnerable_behavior),
            ("fixed_behavior", &case.fixed_behavior),
            ("limitations", &case.limitations),
            ("license", &case.license),
            ("implementation", &case.implementation),
        ] {
            assert!(!value.trim().is_empty(), "{id}: empty {name}");
        }
        assert!(!case.detecting_rules.is_empty(), "{id}");
        for rule in &case.detecting_rules {
            assert!(rules.contains(rule.as_str()), "{id}: unknown rule {rule}");
        }
        assert!(
            case.tests.len() >= 2,
            "{id}: needs an exploit test and a detection test"
        );
        assert!(
            case.source_commit.is_none(),
            "{id}: synthetic cases have no upstream commit"
        );
    }
}

#[test]
fn every_referenced_test_exists_and_the_reproduction_command_names_one() {
    for case in cases().unwrap() {
        for test in &case.tests {
            let needle = format!("fn {test}(");
            assert!(
                TEST_SOURCES.iter().any(|source| source.contains(&needle)),
                "{}: test {test} not found",
                case.id
            );
        }
        assert!(
            case.tests
                .iter()
                .any(|t| case.reproduction.ends_with(t.as_str())),
            "{}: reproduction does not run a listed test",
            case.id
        );
        assert!(
            case.reproduction
                .starts_with("cargo test -p soroban-zk-sentinel-corpus")
        );
    }
}

#[test]
fn every_case_lists_one_exploit_test_and_one_kit_test() {
    for case in cases().unwrap() {
        assert!(
            case.tests.iter().any(|t| t.starts_with("exploit_")),
            "{}",
            case.id
        );
        assert!(
            case.tests.iter().any(|t| t.starts_with("kit_detects_")),
            "{}",
            case.id
        );
    }
}

#[test]
fn every_rule_cited_by_the_checklist_is_a_real_rule() {
    let rules = known_rules();
    for item in soroban_zk_sentinel_core::checklist::CHECKLIST {
        for rule in item.kit_checks {
            assert!(rules.contains(rule), "{}: unknown rule {rule}", item.id);
        }
    }
}

#[test]
fn every_vulnerable_corpus_rule_is_cited_by_some_checklist_item() {
    let cited: BTreeSet<&str> = soroban_zk_sentinel_core::checklist::CHECKLIST
        .iter()
        .flat_map(|item| item.kit_checks.iter().copied())
        .collect();
    for case in cases().unwrap() {
        for rule in &case.detecting_rules {
            assert!(
                cited.contains(rule.as_str()),
                "{}: {rule} is not in the checklist",
                case.id
            );
        }
    }
}
