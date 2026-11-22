use soroban_zk_sentinel_core::render::to_markdown;
use soroban_zk_sentinel_core::sarif::{to_sarif, to_sarif_string};
use soroban_zk_sentinel_core::{
    CheckRecord, Confidence, Finding, FindingClass, Location, Report, Reproduction, RunMetadata,
    Severity,
};

const SARIF_SCHEMA: &str = include_str!("data/sarif-schema-2.1.0.json");

fn validator() -> jsonschema::Validator {
    let schema: serde_json::Value = serde_json::from_str(SARIF_SCHEMA).expect("schema is JSON");
    jsonschema::validator_for(&schema).expect("schema compiles")
}

fn full_report() -> Report {
    let mut metadata = RunMetadata::new();
    metadata.seed = Some(42);
    metadata.backend = Some("groth16-bn254".to_owned());
    metadata.target = Some("contracts/pool".to_owned());
    metadata
        .assumptions
        .insert("protocol".to_owned(), "26".to_owned());
    let mut report = Report::new(metadata);
    report.add_check(CheckRecord::executed("nullifier-single-use", &["FR-10"]));
    report.add_check(CheckRecord::skipped("budget", &["FR-19"], "no | budget configured").unwrap());
    for (i, class) in [
        FindingClass::ConfirmedRuntimeViolation,
        FindingClass::StaticWarning,
        FindingClass::HeuristicSuspicion,
        FindingClass::ManualChecklistItem,
        FindingClass::UnsupportedCheck,
    ]
    .into_iter()
    .enumerate()
    {
        let mut f = Finding::new(
            format!("ZKS-{i}"),
            class,
            Severity::High,
            Confidence::Medium,
            format!("finding {i} | with pipe"),
            "line one\nline two",
        )
        .with_requirements(&["FR-10", "FR-11"])
        .with_evidence("``` evidence with fence ```")
        .with_reproduction(Reproduction {
            seed: Some(42),
            input_hex: Some("abcd".to_owned()),
            command: Some("zk-sentinel check".to_owned()),
        })
        .with_fix_hint("do the right thing");
        if i % 2 == 0 {
            f = f.with_location(Location {
                file: "src/lib.rs".to_owned(),
                line: Some(10),
                column: Some(4),
            });
        }
        report.add_finding(f);
    }
    report
}

#[test]
fn sarif_output_validates_against_the_official_schema() {
    let value = to_sarif(&full_report());
    let v = validator();
    let errors: Vec<String> = v.iter_errors(&value).map(|e| e.to_string()).collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn sarif_for_a_clean_report_validates_and_has_no_results() {
    let value = to_sarif(&Report::new(RunMetadata::new()));
    assert!(validator().is_valid(&value));
    assert_eq!(value["runs"][0]["results"].as_array().unwrap().len(), 0);
}

#[test]
fn schema_validator_is_live_and_rejects_broken_sarif() {
    let mut value = to_sarif(&full_report());
    value["version"] = serde_json::json!("1.0.0");
    assert!(!validator().is_valid(&value));
    let mut value = to_sarif(&full_report());
    value["runs"][0]["results"][0]["level"] = serde_json::json!("fatal");
    assert!(!validator().is_valid(&value));
}

#[test]
fn every_sarif_result_has_a_location_and_positive_line_numbers() {
    let value = to_sarif(&full_report());
    for result in value["runs"][0]["results"].as_array().unwrap() {
        let region = &result["locations"][0]["physicalLocation"]["region"];
        assert!(region["startLine"].as_u64().unwrap() >= 1);
    }
    let fallback = value["runs"][0]["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["properties"]["locationIsFallback"] == true)
        .count();
    assert_eq!(fallback, 2);
}

#[test]
fn sarif_zero_line_is_normalised_to_a_valid_region() {
    let mut report = Report::new(RunMetadata::new());
    report.add_finding(
        Finding::new(
            "R",
            FindingClass::StaticWarning,
            Severity::Low,
            Confidence::Low,
            "t",
            "d",
        )
        .with_location(Location {
            file: "a.rs".to_owned(),
            line: Some(0),
            column: Some(0),
        }),
    );
    assert!(validator().is_valid(&to_sarif(&report)));
}

#[test]
fn sarif_and_markdown_are_deterministic() {
    let a = full_report();
    let mut b = full_report();
    b.findings.reverse();
    b.checks.reverse();
    assert_eq!(to_sarif_string(&a).unwrap(), to_sarif_string(&b).unwrap());
    assert_eq!(to_markdown(&a), to_markdown(&b));
}

#[test]
fn markdown_states_scope_coverage_and_escapes_untrusted_text() {
    let md = to_markdown(&full_report());
    assert!(md.contains("not an audit"));
    assert!(md.contains("## Coverage"));
    assert!(md.contains("| budget | FR-19 | skipped | no \\| budget configured |"));
    assert!(md.contains("finding 0 \\| with pipe") || md.contains("finding 0 | with pipe"));
    assert!(md.contains("````\n``` evidence with fence ```\n````"));
    assert!(!md.contains("line one\nline two"));
}

#[test]
fn clean_reports_never_use_verdict_language() {
    let report = Report::new(RunMetadata::new());
    let md = to_markdown(&report).to_lowercase();
    let sarif = to_sarif_string(&report).unwrap().to_lowercase();
    assert!(md.contains("no findings were produced by the checks that ran"));
    for text in [&md, &sarif] {
        for banned in ["secure", "audited", "bug-free", "is safe", "no issues"] {
            assert!(!text.contains(banned), "found {banned:?}");
        }
    }
}
