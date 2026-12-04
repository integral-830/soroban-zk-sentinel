use soroban_zk_sentinel_core::Result;

use crate::cases::cases;
use crate::runner::{Variant, run_case};

pub const SELF_AUTHORED_NOTICE: &str = "This corpus is synthetic and written by the same project that wrote the checks. The detection rate below measures regressions against known cases; it is not real-world recall and says nothing about bugs the corpus does not contain.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseResult {
    pub id: String,
    pub title: String,
    pub expected_rules: Vec<String>,
    pub missing_rules: Vec<String>,
    pub fixed_findings: usize,
}

impl CaseResult {
    pub fn detected(&self) -> bool {
        self.missing_rules.is_empty()
    }

    pub fn fixed_clean(&self) -> bool {
        self.fixed_findings == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusSummary {
    pub results: Vec<CaseResult>,
}

impl CorpusSummary {
    pub fn total(&self) -> usize {
        self.results.len()
    }

    pub fn detected(&self) -> usize {
        self.results.iter().filter(|r| r.detected()).count()
    }

    pub fn fixed_clean(&self) -> usize {
        self.results.iter().filter(|r| r.fixed_clean()).count()
    }

    pub fn to_markdown(&self) -> String {
        let mut out = String::from("# Corpus regression summary\n\n");
        out.push_str(&format!("> {SELF_AUTHORED_NOTICE}\n\n"));
        out.push_str(&format!(
            "Vulnerable variants detected: {} of {}. Fixed variants with no findings: {} of {}.\n\n",
            self.detected(),
            self.total(),
            self.fixed_clean(),
            self.total()
        ));
        out.push_str("| Case | Title | Detected | Fixed variant clean |\n|---|---|---|---|\n");
        for r in &self.results {
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                r.id,
                r.title.replace('|', "\\|"),
                if r.detected() {
                    "yes".to_owned()
                } else {
                    format!("no (missing {})", r.missing_rules.join(", "))
                },
                if r.fixed_clean() {
                    "yes".to_owned()
                } else {
                    format!("no ({} findings)", r.fixed_findings)
                },
            ));
        }
        out
    }
}

pub fn summarize() -> Result<CorpusSummary> {
    let mut results = Vec::new();
    for case in cases()? {
        let vulnerable = run_case(&case.id, Variant::Vulnerable)?;
        let found = vulnerable.rule_ids();
        let missing_rules = case
            .detecting_rules
            .iter()
            .filter(|rule| !found.contains(&rule.as_str()))
            .cloned()
            .collect();
        let fixed = run_case(&case.id, Variant::Fixed)?;
        results.push(CaseResult {
            id: case.id,
            title: case.title,
            expected_rules: case.detecting_rules,
            missing_rules,
            fixed_findings: fixed.findings.len(),
        });
    }
    Ok(CorpusSummary { results })
}
