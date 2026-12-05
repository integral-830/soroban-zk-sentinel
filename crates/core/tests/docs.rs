use std::collections::BTreeSet;

const STATUS: &str = include_str!("../../../docs/STATUS.md");
const BACKLOG_JSON: &str = include_str!("../../../docs/issues/backlog.json");
const BACKLOG_MD: &str = include_str!("../../../docs/ISSUES_BACKLOG.md");
const SCRIPT: &str = include_str!("../../../scripts/create_issues.sh");
const CONTRIBUTING: &str = include_str!("../../../CONTRIBUTING.md");
const README: &str = include_str!("../../../README.md");
const ROADMAP: &str = include_str!("../../../docs/ROADMAP.md");

#[test]
fn the_status_document_lists_every_requirement() {
    for n in 1..=32 {
        assert!(
            STATUS.contains(&format!("| FR-{n:02} |")),
            "FR-{n:02} missing from docs/STATUS.md"
        );
    }
}

#[test]
fn the_backlog_is_valid_complete_and_in_sync_with_its_generated_files() {
    let value: serde_json::Value = serde_json::from_str(BACKLOG_JSON).unwrap();
    let issues = value["issues"].as_array().unwrap();
    assert!(issues.len() >= 30);
    let mut ids = BTreeSet::new();
    for issue in issues {
        let id = issue["id"].as_str().unwrap();
        assert!(ids.insert(id.to_owned()), "duplicate {id}");
        for field in ["milestone", "title", "summary", "difficulty"] {
            assert!(
                !issue[field].as_str().unwrap().trim().is_empty(),
                "{id}: empty {field}"
            );
        }
        assert!(
            !issue["acceptance"].as_array().unwrap().is_empty(),
            "{id}: no acceptance criteria"
        );
        assert!(
            !issue["requirements"].as_array().unwrap().is_empty(),
            "{id}"
        );
        assert!(
            BACKLOG_MD.contains(&format!("### {id}: ")),
            "{id} missing from the generated markdown"
        );
        assert!(
            SCRIPT.contains(&format!("[{id}]")),
            "{id} missing from the generated script"
        );
        let dependency = issue["depends_on"].as_str().unwrap();
        if !dependency.is_empty() {
            assert!(
                ids.contains(dependency),
                "{id}: depends on {dependency} which must come earlier"
            );
        }
    }
}

#[test]
fn the_documents_are_honest_about_license_status_and_scope() {
    assert!(README.contains("not an audit") || README.contains("Not an audit"));
    assert!(README.contains("Not yet selected"));
    assert!(CONTRIBUTING.contains("no license has been selected"));
    assert!(CONTRIBUTING.contains("Co-authored-by"));
    assert!(ROADMAP.contains("ZKS-I33"));
    assert!(README.contains("A clean run must never be read as a statement"));
}
