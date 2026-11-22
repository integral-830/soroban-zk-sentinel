use std::fmt::Write as _;

use crate::finding::{CheckStatus, Finding, FindingClass, Severity};
use crate::report::Report;

fn class_label(class: FindingClass) -> &'static str {
    match class {
        FindingClass::ConfirmedRuntimeViolation => "Confirmed runtime violation",
        FindingClass::StaticWarning => "Static warning",
        FindingClass::HeuristicSuspicion => "Heuristic suspicion",
        FindingClass::ManualChecklistItem => "Manual checklist item",
        FindingClass::UnsupportedCheck => "Unsupported or unexecuted check",
    }
}

fn severity_label(severity: Severity) -> &'static str {
    match severity {
        Severity::Info => "info",
        Severity::Low => "low",
        Severity::Medium => "medium",
        Severity::High => "high",
        Severity::Critical => "critical",
    }
}

fn status_label(status: CheckStatus) -> &'static str {
    match status {
        CheckStatus::Executed => "executed",
        CheckStatus::Skipped => "skipped",
        CheckStatus::Unsupported => "unsupported",
    }
}

fn cell(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace(['\n', '\r'], " ")
}

fn inline(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

fn fenced(text: &str) -> String {
    let mut longest = 0usize;
    let mut run = 0usize;
    for c in text.chars() {
        if c == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}\n{text}\n{fence}\n")
}

pub fn to_markdown(report: &Report) -> String {
    let mut report = report.clone();
    report.finalize();
    let mut out = String::new();
    let _ = writeln!(out, "# Soroban ZK Sentinel report\n");
    let _ = writeln!(out, "> {}\n", inline(&report.statement));
    let _ = writeln!(out, "## Run metadata\n");
    let _ = writeln!(
        out,
        "- Tool: {} {}",
        inline(&report.metadata.tool_name),
        inline(&report.metadata.tool_version)
    );
    let _ = writeln!(
        out,
        "- Report schema version: {}",
        inline(&report.schema_version)
    );
    if let Some(seed) = report.metadata.seed {
        let _ = writeln!(out, "- Seed: {seed}");
    }
    if let Some(backend) = &report.metadata.backend {
        let _ = writeln!(out, "- Backend: {}", inline(backend));
    }
    if let Some(target) = &report.metadata.target {
        let _ = writeln!(out, "- Target: {}", inline(target));
    }
    for (key, value) in &report.metadata.assumptions {
        let _ = writeln!(
            out,
            "- Assumption `{}`: {}",
            inline(key).replace('`', "'"),
            inline(value)
        );
    }

    let _ = writeln!(out, "\n## Coverage\n");
    if report.checks.is_empty() {
        let _ = writeln!(out, "No checks were recorded.");
    } else {
        let _ = writeln!(out, "| Check | Requirements | Status | Reason |");
        let _ = writeln!(out, "|---|---|---|---|");
        for check in &report.checks {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} |",
                cell(&check.check_id),
                cell(&check.requirements.join(", ")),
                status_label(check.status),
                cell(check.reason.as_deref().unwrap_or(""))
            );
        }
    }

    let _ = writeln!(out, "\n## Findings\n");
    if report.findings.is_empty() {
        let _ = writeln!(out, "No findings were produced by the checks that ran.");
    } else {
        let _ = writeln!(out, "{} finding(s) were produced.\n", report.findings.len());
        let mut current: Option<FindingClass> = None;
        for finding in &report.findings {
            if current != Some(finding.class) {
                let _ = writeln!(out, "### {}\n", class_label(finding.class));
                current = Some(finding.class);
            }
            write_finding(&mut out, finding);
        }
    }
    out
}

fn write_finding(out: &mut String, finding: &Finding) {
    let _ = writeln!(
        out,
        "#### {} ({}, {} confidence)\n",
        inline(&finding.title),
        severity_label(finding.severity),
        match finding.confidence {
            crate::finding::Confidence::Low => "low",
            crate::finding::Confidence::Medium => "medium",
            crate::finding::Confidence::High => "high",
        }
    );
    let _ = writeln!(out, "- Rule: {}", inline(&finding.rule_id));
    if !finding.requirements.is_empty() {
        let _ = writeln!(
            out,
            "- Requirements: {}",
            inline(&finding.requirements.join(", "))
        );
    }
    if let Some(class) = &finding.vulnerability_class {
        let _ = writeln!(out, "- Vulnerability class: {}", inline(class));
    }
    if let Some(location) = &finding.location {
        let _ = writeln!(
            out,
            "- Location: {}{}{}",
            inline(&location.file),
            location.line.map(|l| format!(":{l}")).unwrap_or_default(),
            location.column.map(|c| format!(":{c}")).unwrap_or_default()
        );
    }
    let _ = writeln!(out, "\n{}\n", inline(&finding.description));
    if let Some(evidence) = &finding.evidence {
        let _ = writeln!(out, "Evidence:\n\n{}", fenced(evidence));
    }
    if let Some(reproduction) = &finding.reproduction {
        let mut lines = String::new();
        if let Some(seed) = reproduction.seed {
            let _ = writeln!(lines, "seed: {seed}");
        }
        if let Some(input) = &reproduction.input_hex {
            let _ = writeln!(lines, "input (hex): {input}");
        }
        if let Some(command) = &reproduction.command {
            let _ = writeln!(lines, "command: {command}");
        }
        let _ = writeln!(out, "Reproduction:\n\n{}", fenced(lines.trim_end()));
    }
    if let Some(hint) = &finding.fix_hint {
        let _ = writeln!(out, "Fix hint: {}\n", inline(hint));
    }
}
