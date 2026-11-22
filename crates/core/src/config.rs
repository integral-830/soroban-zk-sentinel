use std::fmt;
use std::path::PathBuf;

use serde::Deserialize;
use toml::Spanned;

pub const MAX_CONFIG_BYTES: usize = 1024 * 1024;
pub const MAX_PUBLIC_INPUTS: usize = 64;
pub const MAX_MUTATIONS_LIMIT: u32 = 100_000;
pub const DEFAULT_MAX_MUTATIONS: u32 = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub source_name: String,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub message: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.line, self.column) {
            (Some(line), Some(column)) => {
                write!(
                    f,
                    "{}:{}:{}: {}",
                    self.source_name, line, column, self.message
                )
            }
            _ => write!(f, "{}: {}", self.source_name, self.message),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Backend {
    Groth16Bn254,
    UltraHonk,
    Risc0Groth16,
}

impl Backend {
    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Groth16Bn254 => "groth16-bn254",
            Backend::UltraHonk => "ultrahonk",
            Backend::Risc0Groth16 => "risc0-groth16",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "groth16-bn254" => Some(Backend::Groth16Bn254),
            "ultrahonk" => Some(Backend::UltraHonk),
            "risc0-groth16" => Some(Backend::Risc0Groth16),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Binding {
    Root,
    Nullifier,
    Recipient,
    Amount,
    ChainId,
    ContractId,
    Unbound,
}

impl Binding {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "root" => Some(Binding::Root),
            "nullifier" => Some(Binding::Nullifier),
            "recipient" => Some(Binding::Recipient),
            "amount" => Some(Binding::Amount),
            "chain_id" => Some(Binding::ChainId),
            "contract_id" => Some(Binding::ContractId),
            "unbound" => Some(Binding::Unbound),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicInputField {
    pub name: String,
    pub binding: Binding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BudgetConfig {
    pub max_cpu_instructions: Option<u64>,
    pub max_memory_bytes: Option<u64>,
    pub max_read_entries: Option<u32>,
    pub max_write_entries: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub crate_path: Option<PathBuf>,
    pub backend: Backend,
    pub verifying_key: Option<PathBuf>,
    pub fixtures: Option<PathBuf>,
    pub public_inputs: Vec<PublicInputField>,
    pub seed: u64,
    pub max_mutations: u32,
    pub budget: BudgetConfig,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    target: Option<RawTarget>,
    verifier: Spanned<RawVerifier>,
    public_inputs: Option<Vec<Spanned<RawField>>>,
    run: Option<RawRun>,
    budget: Option<RawBudget>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTarget {
    crate_path: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVerifier {
    backend: Spanned<String>,
    verifying_key: Option<String>,
    fixtures: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawField {
    name: Spanned<String>,
    binding: Spanned<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRun {
    seed: Option<u64>,
    max_mutations: Option<Spanned<u32>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBudget {
    max_cpu_instructions: Option<u64>,
    max_memory_bytes: Option<u64>,
    max_read_entries: Option<u32>,
    max_write_entries: Option<u32>,
}

struct Ctx<'a> {
    name: &'a str,
    text: &'a str,
}

impl Ctx<'_> {
    fn error_at(&self, offset: usize, message: impl Into<String>) -> ConfigError {
        let offset = offset.min(self.text.len());
        let mut line = 1usize;
        let mut column = 1usize;
        for (index, ch) in self.text.char_indices() {
            if index >= offset {
                break;
            }
            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        ConfigError {
            source_name: self.name.to_owned(),
            line: Some(line),
            column: Some(column),
            message: message.into(),
        }
    }
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    value.len() <= 64 && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Config {
    pub fn parse(source_name: &str, text: &str) -> Result<Config, ConfigError> {
        let ctx = Ctx {
            name: source_name,
            text,
        };
        if text.len() > MAX_CONFIG_BYTES {
            return Err(ConfigError {
                source_name: source_name.to_owned(),
                line: None,
                column: None,
                message: format!("configuration exceeds the {MAX_CONFIG_BYTES} byte limit"),
            });
        }
        let raw: RawConfig = toml::from_str(text).map_err(|e| {
            let offset = e.span().map(|s| s.start).unwrap_or(0);
            ctx.error_at(offset, e.message().to_owned())
        })?;

        let backend_span = raw.verifier.get_ref().backend.span();
        let backend_name = raw.verifier.get_ref().backend.get_ref();
        let backend = Backend::parse(backend_name).ok_or_else(|| {
            ctx.error_at(
                backend_span.start,
                format!(
                    "unknown backend \"{backend_name}\"; expected one of \"groth16-bn254\", \"ultrahonk\", \"risc0-groth16\""
                ),
            )
        })?;

        let raw_fields = raw.public_inputs.unwrap_or_default();
        if raw_fields.len() > MAX_PUBLIC_INPUTS {
            let span = raw_fields[MAX_PUBLIC_INPUTS].span();
            return Err(ctx.error_at(
                span.start,
                format!("at most {MAX_PUBLIC_INPUTS} public inputs are supported"),
            ));
        }
        let mut fields: Vec<PublicInputField> = Vec::new();
        for entry in &raw_fields {
            let field = entry.get_ref();
            let name = field.name.get_ref();
            if !is_identifier(name) {
                return Err(ctx.error_at(
                    field.name.span().start,
                    "public input names must be 1 to 64 characters of [A-Za-z0-9_] and not start with a digit",
                ));
            }
            if fields.iter().any(|f| &f.name == name) {
                return Err(ctx.error_at(
                    field.name.span().start,
                    format!("duplicate public input name \"{name}\""),
                ));
            }
            let binding_name = field.binding.get_ref();
            let binding = Binding::parse(binding_name).ok_or_else(|| {
                ctx.error_at(
                    field.binding.span().start,
                    format!(
                        "unknown binding \"{binding_name}\"; expected one of root, nullifier, recipient, amount, chain_id, contract_id, unbound"
                    ),
                )
            })?;
            fields.push(PublicInputField {
                name: name.clone(),
                binding,
            });
        }

        let run = raw.run;
        let max_mutations = match run.as_ref().and_then(|r| r.max_mutations.as_ref()) {
            Some(value) => {
                let v = *value.get_ref();
                if v == 0 || v > MAX_MUTATIONS_LIMIT {
                    return Err(ctx.error_at(
                        value.span().start,
                        format!("max_mutations must be between 1 and {MAX_MUTATIONS_LIMIT}"),
                    ));
                }
                v
            }
            None => DEFAULT_MAX_MUTATIONS,
        };
        let budget = raw
            .budget
            .map(|b| BudgetConfig {
                max_cpu_instructions: b.max_cpu_instructions,
                max_memory_bytes: b.max_memory_bytes,
                max_read_entries: b.max_read_entries,
                max_write_entries: b.max_write_entries,
            })
            .unwrap_or_default();
        let verifier = raw.verifier.into_inner();
        Ok(Config {
            crate_path: raw.target.and_then(|t| t.crate_path).map(PathBuf::from),
            backend,
            verifying_key: verifier.verifying_key.map(PathBuf::from),
            fixtures: verifier.fixtures.map(PathBuf::from),
            public_inputs: fields,
            seed: run.as_ref().and_then(|r| r.seed).unwrap_or(0),
            max_mutations,
            budget,
        })
    }
}
