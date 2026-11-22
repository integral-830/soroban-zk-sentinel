use soroban_zk_sentinel_core::{
    CheckRecord, CheckStatus, Confidence, Error, Finding, FindingClass, Location,
    NOT_AN_AUDIT_STATEMENT, Report, Reproduction, RunMetadata, SCHEMA_VERSION, Severity,
};

fn sample_finding(rule: &str, severity: Severity, line: u32) -> Finding {
    Finding::new(
        rule,
        FindingClass::ConfirmedRuntimeViolation,
        severity,
        Confidence::High,
        format!("title {rule}"),
        "description",
    )
    .with_requirements(&["FR-10"])
    .with_vulnerability_class("nullifier_reuse")
    .with_location(Location {
        file: "src/lib.rs".to_owned(),
        line: Some(line),
        column: None,
    })
    .with_evidence("accepted twice")
    .with_reproduction(Reproduction {
        seed: Some(7),
        input_hex: Some("00ff".to_owned()),
        command: Some("zk-sentinel check".to_owned()),
    })
    .with_fix_hint("record the nullifier before the transfer")
}

fn sample_report() -> Report {
    let mut metadata = RunMetadata::new();
    metadata.seed = Some(7);
    metadata.backend = Some("groth16-bn254".to_owned());
    metadata
        .assumptions
        .insert("protocol".to_owned(), "26".to_owned());
    let mut report = Report::new(metadata);
    report.add_check(CheckRecord::executed("nullifier-single-use", &["FR-10"]));
    report.add_check(
        CheckRecord::unsupported(
            "ultrahonk-point-mutation",
            &["FR-05"],
            "adapter not implemented",
        )
        .expect("reason supplied"),
    );
    report.add_finding(sample_finding("ZKS-A", Severity::Low, 3));
    report.add_finding(sample_finding("ZKS-B", Severity::Critical, 9));
    report
}

#[test]
fn json_round_trip_preserves_every_field() {
    let report = sample_report();
    let json = report.to_json().expect("serialize");
    let parsed = Report::from_json(&json).expect("parse");
    let mut expected = report.clone();
    expected.finalize();
    assert_eq!(parsed, expected);
}

#[test]
fn report_always_carries_the_not_an_audit_statement_and_schema_version() {
    let report = Report::new(RunMetadata::new());
    assert_eq!(report.statement, NOT_AN_AUDIT_STATEMENT);
    assert_eq!(report.schema_version, SCHEMA_VERSION);
    assert!(report.statement.contains("not an audit"));
}

#[test]
fn output_is_deterministic_regardless_of_insertion_order() {
    let mut forward = sample_report();
    let mut reversed = sample_report();
    reversed.findings.reverse();
    reversed.checks.reverse();
    forward.finalize();
    assert_eq!(forward.to_json().unwrap(), reversed.to_json().unwrap());
}

#[test]
fn findings_sort_by_class_then_descending_severity() {
    let report = sample_report();
    let json = report.to_json().unwrap();
    let parsed = Report::from_json(&json).unwrap();
    assert_eq!(parsed.findings[0].rule_id, "ZKS-B");
    assert_eq!(parsed.findings[1].rule_id, "ZKS-A");
}

#[test]
fn skipped_and_unsupported_checks_must_state_a_reason() {
    assert!(matches!(
        CheckRecord::skipped("c", &["FR-05"], "  "),
        Err(Error::InvalidCheckRecord(_))
    ));
    assert!(matches!(
        CheckRecord::unsupported("c", &["FR-05"], ""),
        Err(Error::InvalidCheckRecord(_))
    ));
    let record = CheckRecord::unsupported("c", &["FR-05"], "no adapter").unwrap();
    assert_eq!(record.status, CheckStatus::Unsupported);
}

#[test]
fn unknown_schema_version_is_rejected() {
    let mut report = sample_report();
    report.schema_version = "0.0.1".to_owned();
    let json = serde_json::to_string(&report).unwrap();
    assert!(matches!(
        Report::from_json(&json),
        Err(Error::UnsupportedSchemaVersion { .. })
    ));
}

#[test]
fn malformed_and_oversized_input_returns_errors_without_panicking() {
    for hostile in [
        "",
        "{",
        "null",
        "[]",
        "{\"schema_version\":1}",
        "\u{0}\u{0}",
    ] {
        assert!(Report::from_json(hostile).is_err(), "accepted {hostile:?}");
    }
    let oversized = " ".repeat(soroban_zk_sentinel_core::report::MAX_REPORT_JSON_BYTES + 1);
    assert!(matches!(
        Report::from_json(&oversized),
        Err(Error::InputTooLarge { .. })
    ));
}

#[test]
fn unknown_fields_are_rejected() {
    let report = sample_report();
    let mut value: serde_json::Value = serde_json::to_value(&report).unwrap();
    value["unexpected"] = serde_json::Value::Bool(true);
    assert!(Report::from_json(&value.to_string()).is_err());
}
