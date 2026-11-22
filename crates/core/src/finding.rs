use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingClass {
    ConfirmedRuntimeViolation,
    StaticWarning,
    HeuristicSuspicion,
    ManualChecklistItem,
    UnsupportedCheck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub file: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reproduction {
    pub seed: Option<u64>,
    pub input_hex: Option<String>,
    pub command: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub rule_id: String,
    pub class: FindingClass,
    pub severity: Severity,
    pub confidence: Confidence,
    pub title: String,
    pub description: String,
    pub requirements: Vec<String>,
    pub vulnerability_class: Option<String>,
    pub location: Option<Location>,
    pub evidence: Option<String>,
    pub reproduction: Option<Reproduction>,
    pub fix_hint: Option<String>,
}

impl Finding {
    pub fn new(
        rule_id: impl Into<String>,
        class: FindingClass,
        severity: Severity,
        confidence: Confidence,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Finding {
            rule_id: rule_id.into(),
            class,
            severity,
            confidence,
            title: title.into(),
            description: description.into(),
            requirements: Vec::new(),
            vulnerability_class: None,
            location: None,
            evidence: None,
            reproduction: None,
            fix_hint: None,
        }
    }

    pub fn with_requirements(mut self, requirements: &[&str]) -> Self {
        self.requirements = requirements.iter().map(|r| (*r).to_owned()).collect();
        self
    }

    pub fn with_vulnerability_class(mut self, class: impl Into<String>) -> Self {
        self.vulnerability_class = Some(class.into());
        self
    }

    pub fn with_location(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    pub fn with_evidence(mut self, evidence: impl Into<String>) -> Self {
        self.evidence = Some(evidence.into());
        self
    }

    pub fn with_reproduction(mut self, reproduction: Reproduction) -> Self {
        self.reproduction = Some(reproduction);
        self
    }

    pub fn with_fix_hint(mut self, hint: impl Into<String>) -> Self {
        self.fix_hint = Some(hint.into());
        self
    }

    pub(crate) fn sort_key(
        &self,
    ) -> (
        FindingClass,
        std::cmp::Reverse<Severity>,
        &str,
        Option<&Location>,
        &str,
    ) {
        (
            self.class,
            std::cmp::Reverse(self.severity),
            self.rule_id.as_str(),
            self.location.as_ref(),
            self.title.as_str(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Executed,
    Skipped,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRecord {
    pub check_id: String,
    pub requirements: Vec<String>,
    pub status: CheckStatus,
    pub reason: Option<String>,
}

impl CheckRecord {
    pub fn executed(check_id: impl Into<String>, requirements: &[&str]) -> Self {
        CheckRecord {
            check_id: check_id.into(),
            requirements: requirements.iter().map(|r| (*r).to_owned()).collect(),
            status: CheckStatus::Executed,
            reason: None,
        }
    }

    pub fn skipped(
        check_id: impl Into<String>,
        requirements: &[&str],
        reason: impl Into<String>,
    ) -> Result<Self> {
        Self::with_reason(check_id, requirements, CheckStatus::Skipped, reason)
    }

    pub fn unsupported(
        check_id: impl Into<String>,
        requirements: &[&str],
        reason: impl Into<String>,
    ) -> Result<Self> {
        Self::with_reason(check_id, requirements, CheckStatus::Unsupported, reason)
    }

    fn with_reason(
        check_id: impl Into<String>,
        requirements: &[&str],
        status: CheckStatus,
        reason: impl Into<String>,
    ) -> Result<Self> {
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err(Error::InvalidCheckRecord(
                "a skipped or unsupported check must state a reason".to_owned(),
            ));
        }
        Ok(CheckRecord {
            check_id: check_id.into(),
            requirements: requirements.iter().map(|r| (*r).to_owned()).collect(),
            status,
            reason: Some(reason),
        })
    }
}
