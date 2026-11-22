use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::error::{Error, Result};
use crate::finding::{Finding, FindingClass, Severity};
use crate::report::Report;

pub const SARIF_VERSION: &str = "2.1.0";
pub const SARIF_SCHEMA_URI: &str = "https://json.schemastore.org/sarif-2.1.0.json";
const FALLBACK_URI: &str = "zk-sentinel.toml";

fn level(finding: &Finding) -> &'static str {
    match finding.class {
        FindingClass::UnsupportedCheck | FindingClass::ManualChecklistItem => "note",
        _ => match finding.severity {
            Severity::Critical | Severity::High => "error",
            Severity::Medium | Severity::Low => "warning",
            Severity::Info => "note",
        },
    }
}

fn class_name(class: FindingClass) -> &'static str {
    match class {
        FindingClass::ConfirmedRuntimeViolation => "confirmed_runtime_violation",
        FindingClass::StaticWarning => "static_warning",
        FindingClass::HeuristicSuspicion => "heuristic_suspicion",
        FindingClass::ManualChecklistItem => "manual_checklist_item",
        FindingClass::UnsupportedCheck => "unsupported_check",
    }
}

fn severity_name(severity: Severity) -> &'static str {
    match severity {
        Severity::Info => "info",
        Severity::Low => "low",
        Severity::Medium => "medium",
        Severity::High => "high",
        Severity::Critical => "critical",
    }
}

pub fn to_sarif(report: &Report) -> Value {
    let mut report = report.clone();
    report.finalize();

    let mut rules: BTreeMap<&str, &Finding> = BTreeMap::new();
    for finding in &report.findings {
        rules.entry(finding.rule_id.as_str()).or_insert(finding);
    }
    let rule_ids: Vec<&str> = rules.keys().copied().collect();
    let rule_values: Vec<Value> = rules
        .iter()
        .map(|(id, finding)| {
            let mut rule = json!({
                "id": id,
                "name": id,
                "shortDescription": { "text": finding.title },
                "fullDescription": { "text": finding.description },
            });
            if let Some(hint) = &finding.fix_hint {
                rule["help"] = json!({ "text": hint });
            }
            rule
        })
        .collect();

    let results: Vec<Value> = report
        .findings
        .iter()
        .map(|finding| {
            let (uri, line, column, fallback) = match &finding.location {
                Some(location) => (
                    location.file.clone(),
                    location.line.filter(|l| *l >= 1),
                    location.column.filter(|c| *c >= 1),
                    false,
                ),
                None => (
                    report
                        .metadata
                        .target
                        .clone()
                        .unwrap_or_else(|| FALLBACK_URI.to_owned()),
                    None,
                    None,
                    true,
                ),
            };
            let mut region = Map::new();
            region.insert("startLine".to_owned(), json!(line.unwrap_or(1)));
            if let Some(column) = column {
                region.insert("startColumn".to_owned(), json!(column));
            }
            let mut properties = Map::new();
            properties.insert("class".to_owned(), json!(class_name(finding.class)));
            properties.insert(
                "severity".to_owned(),
                json!(severity_name(finding.severity)),
            );
            properties.insert(
                "confidence".to_owned(),
                json!(match finding.confidence {
                    crate::finding::Confidence::Low => "low",
                    crate::finding::Confidence::Medium => "medium",
                    crate::finding::Confidence::High => "high",
                }),
            );
            properties.insert("requirements".to_owned(), json!(finding.requirements));
            properties.insert("locationIsFallback".to_owned(), json!(fallback));
            if let Some(class) = &finding.vulnerability_class {
                properties.insert("vulnerabilityClass".to_owned(), json!(class));
            }
            if let Some(evidence) = &finding.evidence {
                properties.insert("evidence".to_owned(), json!(evidence));
            }
            if let Some(reproduction) = &finding.reproduction {
                properties.insert(
                    "reproduction".to_owned(),
                    json!({
                        "seed": reproduction.seed,
                        "inputHex": reproduction.input_hex,
                        "command": reproduction.command,
                    }),
                );
            }
            if let Some(hint) = &finding.fix_hint {
                properties.insert("fixHint".to_owned(), json!(hint));
            }
            json!({
                "ruleId": finding.rule_id,
                "ruleIndex": rule_ids.iter().position(|id| *id == finding.rule_id).unwrap_or(0),
                "level": level(finding),
                "message": { "text": finding.description },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": uri },
                        "region": Value::Object(region),
                    }
                }],
                "properties": Value::Object(properties),
            })
        })
        .collect();

    let checks: Vec<Value> = report
        .checks
        .iter()
        .map(|c| {
            json!({
                "checkId": c.check_id,
                "requirements": c.requirements,
                "status": match c.status {
                    crate::finding::CheckStatus::Executed => "executed",
                    crate::finding::CheckStatus::Skipped => "skipped",
                    crate::finding::CheckStatus::Unsupported => "unsupported",
                },
                "reason": c.reason,
            })
        })
        .collect();

    json!({
        "$schema": SARIF_SCHEMA_URI,
        "version": SARIF_VERSION,
        "runs": [{
            "tool": { "driver": {
                "name": report.metadata.tool_name,
                "version": report.metadata.tool_version,
                "rules": rule_values,
            }},
            "results": results,
            "properties": {
                "statement": report.statement,
                "reportSchemaVersion": report.schema_version,
                "seed": report.metadata.seed,
                "backend": report.metadata.backend,
                "target": report.metadata.target,
                "assumptions": report.metadata.assumptions,
                "checks": checks,
            },
        }],
    })
}

pub fn to_sarif_string(report: &Report) -> Result<String> {
    serde_json::to_string_pretty(&to_sarif(report)).map_err(|e| Error::Json(e.to_string()))
}
