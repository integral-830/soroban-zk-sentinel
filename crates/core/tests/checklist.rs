use std::collections::BTreeSet;

use soroban_zk_sentinel_core::checklist::{CHECKLIST, findings, items_for, to_markdown};
use soroban_zk_sentinel_core::{FindingClass, VulnClass};

const PUBLISHED: &str = include_str!("../../../docs/AUDIT_CHECKLIST.md");

#[test]
fn every_taxonomy_class_has_at_least_one_item() {
    for class in VulnClass::ALL {
        assert!(
            items_for(class).next().is_some(),
            "no item for {}",
            class.slug()
        );
    }
}

#[test]
fn every_item_cites_a_kit_check_or_a_manual_step_and_ids_are_unique_and_sequential() {
    let mut ids = BTreeSet::new();
    for (i, item) in CHECKLIST.iter().enumerate() {
        assert!(ids.insert(item.id), "duplicate {}", item.id);
        assert_eq!(item.id, format!("CL-{:02}", i + 1));
        assert!(!item.question.trim().is_empty());
        assert!(
            !item.kit_checks.is_empty() || item.manual_step.is_some_and(|s| !s.trim().is_empty()),
            "{} cites neither a kit check nor a manual step",
            item.id
        );
        for rule in item.kit_checks {
            assert!(rule.starts_with("ZKS-"), "{rule}");
        }
    }
}

#[test]
fn the_published_document_matches_the_generated_one() {
    if std::env::var_os("ZKS_REGENERATE_DOCS").is_some() {
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/AUDIT_CHECKLIST.md"),
            to_markdown(),
        )
        .unwrap();
        return;
    }
    assert_eq!(
        PUBLISHED,
        to_markdown(),
        "run with ZKS_REGENERATE_DOCS=1 to refresh docs/AUDIT_CHECKLIST.md"
    );
}

#[test]
fn the_document_states_it_is_not_an_audit_and_uses_no_verdict_words() {
    let lower = to_markdown().to_lowercase();
    assert!(lower.contains("not an audit"));
    for banned in ["is secure", "is safe", "audited", "bug-free"] {
        assert!(!lower.contains(banned), "{banned}");
    }
}

#[test]
fn checklist_findings_are_manual_items_with_requirements() {
    let all = findings();
    assert_eq!(all.len(), CHECKLIST.len());
    assert!(
        all.iter()
            .all(|f| f.class == FindingClass::ManualChecklistItem)
    );
    assert!(
        all.iter()
            .all(|f| !f.requirements.is_empty() && f.vulnerability_class.is_some())
    );
}
