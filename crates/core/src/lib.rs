pub mod adapter;
pub mod checklist;
pub mod config;
pub mod error;
pub mod finding;
pub mod render;
pub mod report;
pub mod rng;
pub mod sarif;
pub mod taxonomy;

pub use config::{Backend, Binding, BudgetConfig, Config, ConfigError, PublicInputField};
pub use error::{Error, Result};
pub use finding::{
    CheckRecord, CheckStatus, Confidence, Finding, FindingClass, Location, Reproduction, Severity,
};
pub use report::{NOT_AN_AUDIT_STATEMENT, Report, RunMetadata, SCHEMA_VERSION};
pub use taxonomy::VulnClass;

pub const PROJECT_NAME: &str = "Soroban ZK Sentinel";

#[cfg(test)]
mod tests {
    use super::PROJECT_NAME;

    #[test]
    fn project_name_is_stable() {
        assert_eq!(PROJECT_NAME, "Soroban ZK Sentinel");
    }
}
