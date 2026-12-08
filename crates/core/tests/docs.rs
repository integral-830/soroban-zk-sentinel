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

const ALLOWED_TYPES: [&str; 12] = [
    "bug",
    "enhancement",
    "feature",
    "documentation",
    "refactor",
    "performance",
    "research",
    "testing",
    "regression",
    "benchmark",
    "reproducibility",
    "coverage",
];
const ALLOWED_AREAS: [&str; 12] = [
    "cryptography",
    "groth16",
    "soroban",
    "verifier",
    "pool",
    "corpus",
    "checks",
    "static-analysis",
    "fuzzing",
    "cli",
    "reporting",
    "ci",
];
const ALLOWED_SECURITY: [&str; 8] = [
    "Critical",
    "High",
    "medium",
    "low",
    "false-positive",
    "false-negative",
    "soundness",
    "threat-model",
];
const PR_TEMPLATE: &str = include_str!("../../../.github/pull_request_template.md");
const LABEL_SCRIPT: &str = include_str!("../../../scripts/create_labels.sh");

#[test]
fn the_backlog_is_valid_complete_and_in_sync_with_its_generated_files() {
    let value: serde_json::Value = serde_json::from_str(BACKLOG_JSON).unwrap();
    let issues = value["issues"].as_array().unwrap();
    assert!(issues.len() >= 100, "only {} issues", issues.len());
    let mut ids: Vec<String> = Vec::new();
    for issue in issues {
        let id = issue["id"].as_str().unwrap().to_owned();
        assert!(!ids.contains(&id), "duplicate {id}");
        for field in ["milestone", "title", "summary"] {
            assert!(
                !issue[field].as_str().unwrap().trim().is_empty(),
                "{id}: empty {field}"
            );
        }
        assert!(
            !issue["title"].as_str().unwrap().contains('"'),
            "{id}: quote in title"
        );
        assert!(
            !issue["acceptance"].as_array().unwrap().is_empty(),
            "{id}: no acceptance criteria"
        );
        assert!(
            !issue["steps"].as_array().unwrap().is_empty(),
            "{id}: no steps"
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
        for dependency in issue["depends_on"].as_array().unwrap() {
            let dependency = dependency.as_str().unwrap();
            assert!(
                ids.iter().any(|known| known == dependency),
                "{id}: blocker {dependency} must come earlier"
            );
            assert!(
                SCRIPT.contains(&format!("{{{{{dependency}}}}}")),
                "{id}: blocker {dependency} not rendered"
            );
        }
        ids.push(id);
    }
}

#[test]
fn every_issue_uses_only_the_agreed_labels_with_one_difficulty_and_one_priority() {
    let value: serde_json::Value = serde_json::from_str(BACKLOG_JSON).unwrap();
    for issue in value["issues"].as_array().unwrap() {
        let id = issue["id"].as_str().unwrap();
        let labels: Vec<&str> = issue["labels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l.as_str().unwrap())
            .collect();
        let difficulty: Vec<_> = labels
            .iter()
            .filter(|l| l.starts_with("difficulty: "))
            .collect();
        let priority: Vec<_> = labels
            .iter()
            .filter(|l| l.starts_with("Priority: "))
            .collect();
        assert_eq!((difficulty.len(), priority.len()), (1, 1), "{id}");
        assert!(
            ["Easy", "Medium", "Hard", "Expert"].contains(
                &&labels
                    .iter()
                    .find(|l| l.starts_with("difficulty: "))
                    .unwrap()[12..]
            ),
            "{id}"
        );
        assert!(
            ["P0", "P1", "P2", "P3"]
                .contains(&&labels.iter().find(|l| l.starts_with("Priority: ")).unwrap()[10..]),
            "{id}"
        );
        assert!(
            labels.iter().any(|l| ALLOWED_TYPES.contains(l)),
            "{id}: no type label"
        );
        for label in &labels {
            let known = label.starts_with("difficulty: ")
                || label.starts_with("Priority: ")
                || ALLOWED_TYPES.contains(label)
                || ["good first issue", "help-wanted"].contains(label)
                || label
                    .strip_prefix("area: ")
                    .is_some_and(|a| ALLOWED_AREAS.contains(&a))
                || label
                    .strip_prefix("security: ")
                    .is_some_and(|s| ALLOWED_SECURITY.contains(&s));
            assert!(known, "{id}: unknown label {label}");
        }
        if labels.contains(&"good first issue") {
            assert!(
                labels.contains(&"difficulty: Easy"),
                "{id}: good first issue must be Easy"
            );
        }
        if issue["owner"].as_bool().unwrap() {
            assert!(
                !labels.contains(&"good first issue") && !labels.contains(&"help-wanted"),
                "{id}: maintainer task labelled for contributors"
            );
        }
    }
}

#[test]
fn the_label_script_creates_the_whole_taxonomy() {
    for label in [
        "difficulty: Expert",
        "security: Critical",
        "security: false-positive",
        "Priority: P0",
        "regression",
        "area: static-analysis",
        "good first issue",
        "help-wanted",
    ] {
        assert!(
            LABEL_SCRIPT.contains(&format!("'{label}'"))
                || LABEL_SCRIPT.contains(&format!("label {label} ")),
            "label {label} missing from create_labels.sh"
        );
    }
}

#[test]
fn the_pull_request_template_covers_what_acceptance_requires() {
    for section in [
        "## Dependencies",
        "## Scope",
        "## Tests",
        "## Verification",
        "## Safety and security",
        "## Documentation",
        "## AI assistance disclosure",
        "## Commit hygiene",
        "Closes #",
    ] {
        assert!(PR_TEMPLATE.contains(section), "template lacks {section}");
    }
    assert!(PR_TEMPLATE.contains("merged into `main`"));
    assert!(PR_TEMPLATE.contains("No `Co-authored-by` trailers"));
}

#[test]
fn the_documents_are_honest_about_license_status_and_scope() {
    assert!(README.contains("not an audit") || README.contains("Not an audit"));
    assert!(README.contains("Not yet selected"));
    assert!(CONTRIBUTING.contains("no license has been selected"));
    assert!(CONTRIBUTING.contains("Blocked by"));
    assert!(CONTRIBUTING.contains("Co-authored-by"));
    assert!(ROADMAP.contains("ZKS-I001"));
    assert!(README.contains("A clean run must never be read as a statement"));
}
