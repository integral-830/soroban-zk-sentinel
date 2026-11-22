use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::finding::{CheckRecord, Finding};

pub const SCHEMA_VERSION: &str = "1.0.0";
pub const TOOL_NAME: &str = "zk-sentinel";
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_REPORT_JSON_BYTES: usize = 16 * 1024 * 1024;

pub const NOT_AN_AUDIT_STATEMENT: &str = "This report is not an audit. It lists the checks that were run, skipped, or unsupported, and the findings those checks produced. The absence of findings does not establish that the target is correct, private, or free of vulnerabilities. Circuit soundness, trusted-setup integrity, and proof-generation randomness are out of scope.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunMetadata {
    pub tool_name: String,
    pub tool_version: String,
    pub seed: Option<u64>,
    pub backend: Option<String>,
    pub target: Option<String>,
    pub assumptions: BTreeMap<String, String>,
}

impl RunMetadata {
    pub fn new() -> Self {
        RunMetadata {
            tool_name: TOOL_NAME.to_owned(),
            tool_version: TOOL_VERSION.to_owned(),
            seed: None,
            backend: None,
            target: None,
            assumptions: BTreeMap::new(),
        }
    }
}

impl Default for RunMetadata {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema_version: String,
    pub statement: String,
    pub metadata: RunMetadata,
    pub checks: Vec<CheckRecord>,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn new(metadata: RunMetadata) -> Self {
        Report {
            schema_version: SCHEMA_VERSION.to_owned(),
            statement: NOT_AN_AUDIT_STATEMENT.to_owned(),
            metadata,
            checks: Vec::new(),
            findings: Vec::new(),
        }
    }

    pub fn add_check(&mut self, record: CheckRecord) {
        self.checks.push(record);
    }

    pub fn add_finding(&mut self, finding: Finding) {
        self.findings.push(finding);
    }

    pub fn finalize(&mut self) {
        self.findings
            .sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        self.findings.dedup();
        self.checks.sort_by(|a, b| a.check_id.cmp(&b.check_id));
    }

    pub fn to_json(&self) -> Result<String> {
        let mut canonical = self.clone();
        canonical.finalize();
        serde_json::to_string_pretty(&canonical).map_err(|e| Error::Json(e.to_string()))
    }

    pub fn from_json(input: &str) -> Result<Self> {
        if input.len() > MAX_REPORT_JSON_BYTES {
            return Err(Error::InputTooLarge {
                limit: MAX_REPORT_JSON_BYTES,
                actual: input.len(),
            });
        }
        let report: Report = serde_json::from_str(input).map_err(|e| Error::Json(e.to_string()))?;
        if report.schema_version != SCHEMA_VERSION {
            return Err(Error::UnsupportedSchemaVersion {
                expected: SCHEMA_VERSION.to_owned(),
                found: report.schema_version,
            });
        }
        Ok(report)
    }
}
