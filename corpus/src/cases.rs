use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusCase {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub category: String,
    pub severity: String,
    pub confidence: String,
    pub layer: String,
    pub backend: String,
    pub source: String,
    pub source_commit: Option<String>,
    pub root_cause: String,
    pub impact: String,
    pub preconditions: String,
    pub reproduction: String,
    pub vulnerable_behavior: String,
    pub fixed_behavior: String,
    pub detecting_rules: Vec<String>,
    pub tests: Vec<String>,
    pub limitations: String,
    pub license: String,
    pub implementation: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    schema_version: String,
    cases: Vec<CorpusCase>,
}

pub const CATALOG_SCHEMA_VERSION: &str = "1";

pub fn cases() -> soroban_zk_sentinel_core::Result<Vec<CorpusCase>> {
    let catalog: Catalog = serde_json::from_str(include_str!("../cases.json"))
        .map_err(|e| soroban_zk_sentinel_core::Error::Json(e.to_string()))?;
    if catalog.schema_version != CATALOG_SCHEMA_VERSION {
        return Err(soroban_zk_sentinel_core::Error::UnsupportedSchemaVersion {
            expected: CATALOG_SCHEMA_VERSION.to_owned(),
            found: catalog.schema_version,
        });
    }
    Ok(catalog.cases)
}
