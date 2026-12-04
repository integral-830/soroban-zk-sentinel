use std::collections::BTreeSet;

use soroban_zk_sentinel_corpus::{SELF_AUTHORED_NOTICE, cases, summarize};

#[test]
fn the_corpus_has_at_least_twenty_cases_and_every_one_is_detected_with_a_clean_fix() {
    let summary = summarize().unwrap();
    assert!(summary.total() >= 20, "only {} cases", summary.total());
    for r in &summary.results {
        assert!(r.detected(), "{} missing {:?}", r.id, r.missing_rules);
        assert!(
            r.fixed_clean(),
            "{} fixed variant has {} findings",
            r.id,
            r.fixed_findings
        );
    }
    assert_eq!(summary.detected(), summary.total());
    assert_eq!(summary.fixed_clean(), summary.total());
}

#[test]
fn the_markdown_summary_labels_the_figure_as_self_authored() {
    let summary = summarize().unwrap();
    let md = summary.to_markdown();
    assert!(md.contains(SELF_AUTHORED_NOTICE));
    assert!(md.contains("not real-world recall"));
    assert!(md.contains(&format!("{} of {}", summary.total(), summary.total())));
    assert!(md.lines().filter(|l| l.starts_with("| ZKS-C")).count() == summary.total());
}

#[test]
fn the_corpus_spans_several_vulnerability_classes_and_layers() {
    let all = cases().unwrap();
    let categories: BTreeSet<_> = all.iter().map(|c| c.category.as_str()).collect();
    let layers: BTreeSet<_> = all.iter().map(|c| c.layer.as_str()).collect();
    assert!(categories.len() >= 9, "{categories:?}");
    assert_eq!(layers, BTreeSet::from(["admin", "pool", "verifier"]));
}
