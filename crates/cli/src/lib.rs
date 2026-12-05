mod args;
mod scaffold;

use std::fs;
use std::io::Write;
use std::path::Path;

use soroban_zk_sentinel_checks::check_verifying_key;
use soroban_zk_sentinel_core::checklist;
use soroban_zk_sentinel_core::render::to_markdown;
use soroban_zk_sentinel_core::report::MAX_REPORT_JSON_BYTES;
use soroban_zk_sentinel_core::sarif::to_sarif_string;
use soroban_zk_sentinel_core::{
    Backend, CheckRecord, Config, Finding, FindingClass, Report, RunMetadata, Severity,
};
use soroban_zk_sentinel_corpus::{Variant, cases, run_case, summarize};
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;
use soroban_zk_sentinel_lint::{AnalyzeOptions, analyze_crate};

pub const SOROBAN_SDK_VERSION: &str = "29.0.1";
const MAX_INPUT_FILE_BYTES: u64 = 1024 * 1024;
const DEFAULT_CONFIG_FILE: &str = "zk-sentinel.toml";

pub const USAGE: &str = "zk-sentinel: pre-audit security testing for Stellar ZK contracts (pre-alpha, not an audit)

USAGE:
    zk-sentinel init   [--dir DIR] [--force] [--fuzz]
    zk-sentinel check  [--config FILE] [--crate-path DIR] [--corpus ID|all] [--variant vulnerable|fixed]
                       [--deployed-fingerprint HEX] [--seed N] [--include-checklist]
                       [--format md|json|sarif] [--output FILE] [--fail-on info|low|medium|high|critical|never]
    zk-sentinel report [--input FILE] [--format md|json|sarif] [--output FILE]
    zk-sentinel report --checklist
    zk-sentinel report --corpus-summary
    zk-sentinel --version

EXIT CODES:
    0  no findings at or above the --fail-on level (default: high)
    1  at least one finding at or above the --fail-on level
    2  usage, configuration or input error

Runtime campaigns need a contract target. Use --corpus to run the bundled synthetic cases, or follow
docs/HARNESS.md to run the library against your own contract. Without a target, only static checks run
and the report says so.
";

fn fail(err: &mut dyn Write, message: impl std::fmt::Display) -> i32 {
    let _ = writeln!(err, "error: {message}");
    2
}

pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match args.first().map(String::as_str) {
        None => {
            let _ = write!(err, "{USAGE}");
            2
        }
        Some("--help" | "-h" | "help") => {
            let _ = write!(out, "{USAGE}");
            0
        }
        Some("--version" | "-V") => {
            let _ = writeln!(
                out,
                "zk-sentinel {}",
                soroban_zk_sentinel_core::report::TOOL_VERSION
            );
            0
        }
        Some("init") => init(&args[1..], out, err),
        Some("check") => check(&args[1..], out, err),
        Some("report") => report(&args[1..], out, err),
        Some(other) => fail(err, format!("unknown command \"{other}\"; try --help")),
    }
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, String> {
    let meta = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("{}: not a regular file", path.display()));
    }
    if meta.len() > MAX_INPUT_FILE_BYTES.max(MAX_REPORT_JSON_BYTES as u64) {
        return Err(format!(
            "{}: file is larger than the allowed input size",
            path.display()
        ));
    }
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn init(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let flags = match args::parse(args, &["dir"], &["force", "fuzz"]) {
        Ok(flags) => flags,
        Err(message) => return fail(err, message),
    };
    let dir = Path::new(flags.value("dir").unwrap_or("."));
    let mut files: Vec<(std::path::PathBuf, &str)> =
        vec![(dir.join(DEFAULT_CONFIG_FILE), scaffold::CONFIG_TEMPLATE)];
    if flags.has("fuzz") {
        files.push((dir.join("fuzz/Cargo.toml"), scaffold::FUZZ_CARGO_TEMPLATE));
        files.push((
            dir.join("fuzz/fuzz_targets/verify_proof.rs"),
            scaffold::FUZZ_TARGET_TEMPLATE,
        ));
    }
    if !flags.has("force") {
        for (path, _) in &files {
            if path.exists() {
                return fail(
                    err,
                    format!(
                        "{} already exists; use --force to overwrite",
                        path.display()
                    ),
                );
            }
        }
    }
    for (path, content) in &files {
        if let Some(parent) = path.parent()
            && let Err(e) = fs::create_dir_all(parent)
        {
            return fail(err, format!("{}: {e}", parent.display()));
        }
        if let Err(e) = fs::write(path, content) {
            return fail(err, format!("{}: {e}", path.display()));
        }
        let _ = writeln!(out, "created {}", path.display());
    }
    let _ = writeln!(
        out,
        "next: zk-sentinel check --crate-path <your contract crate>"
    );
    0
}

fn parse_severity(value: &str) -> Result<Option<Severity>, String> {
    match value {
        "never" => Ok(None),
        "info" => Ok(Some(Severity::Info)),
        "low" => Ok(Some(Severity::Low)),
        "medium" => Ok(Some(Severity::Medium)),
        "high" => Ok(Some(Severity::High)),
        "critical" => Ok(Some(Severity::Critical)),
        other => Err(format!("unknown --fail-on level \"{other}\"")),
    }
}

fn decode_key(bytes: Vec<u8>) -> Vec<u8> {
    let text = String::from_utf8_lossy(&bytes);
    let trimmed = text.trim();
    let is_hex = trimmed.len() >= 2
        && trimmed.len().is_multiple_of(2)
        && trimmed.chars().all(|c| c.is_ascii_hexdigit());
    if is_hex {
        (0..trimmed.len() / 2)
            .filter_map(|i| u8::from_str_radix(&trimmed[2 * i..2 * i + 2], 16).ok())
            .collect()
    } else {
        bytes
    }
}

fn render(report: &Report, format: &str) -> Result<String, String> {
    match format {
        "md" => Ok(to_markdown(report)),
        "json" => report.to_json().map_err(|e| e.to_string()),
        "sarif" => to_sarif_string(report).map_err(|e| e.to_string()),
        other => Err(format!("unknown format \"{other}\"; use md, json or sarif")),
    }
}

fn emit(
    text: &str,
    output: Option<&str>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), i32> {
    match output {
        Some(path) => match fs::write(path, text) {
            Ok(()) => {
                let _ = writeln!(out, "report written to {path}");
                Ok(())
            }
            Err(e) => Err(fail(err, format!("{path}: {e}"))),
        },
        None => {
            let _ = write!(out, "{text}");
            Ok(())
        }
    }
}

fn check(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let flags = match args::parse(
        args,
        &[
            "config",
            "crate-path",
            "corpus",
            "variant",
            "deployed-fingerprint",
            "seed",
            "format",
            "output",
            "fail-on",
        ],
        &["include-checklist"],
    ) {
        Ok(flags) => flags,
        Err(message) => return fail(err, message),
    };
    let format = flags.value("format").unwrap_or("md");
    if !["md", "json", "sarif"].contains(&format) {
        return fail(
            err,
            format!("unknown format \"{format}\"; use md, json or sarif"),
        );
    }
    let fail_on = match parse_severity(flags.value("fail-on").unwrap_or("high")) {
        Ok(level) => level,
        Err(message) => return fail(err, message),
    };
    let variant = match flags.value("variant").unwrap_or("vulnerable") {
        "vulnerable" => Variant::Vulnerable,
        "fixed" => Variant::Fixed,
        other => return fail(err, format!("unknown --variant \"{other}\"")),
    };
    let cli_seed = match flags.value("seed").map(str::parse::<u64>).transpose() {
        Ok(seed) => seed,
        Err(_) => return fail(err, "--seed must be an unsigned integer"),
    };
    if let Some(fingerprint) = flags.value("deployed-fingerprint")
        && (fingerprint.len() != 64 || !fingerprint.chars().all(|c| c.is_ascii_hexdigit()))
    {
        return fail(
            err,
            "--deployed-fingerprint must be 64 hexadecimal characters",
        );
    }

    let config_path = match flags.value("config") {
        Some(path) => Some(path.to_owned()),
        None if Path::new(DEFAULT_CONFIG_FILE).is_file() => Some(DEFAULT_CONFIG_FILE.to_owned()),
        None => None,
    };
    let config = match &config_path {
        Some(path) => {
            let bytes = match read_bounded(Path::new(path)) {
                Ok(bytes) => bytes,
                Err(message) => return fail(err, message),
            };
            let text = match String::from_utf8(bytes) {
                Ok(text) => text,
                Err(_) => return fail(err, format!("{path}: configuration is not valid UTF-8")),
            };
            match Config::parse(path, &text) {
                Ok(config) => Some(config),
                Err(error) => return fail(err, error),
            }
        }
        None => None,
    };

    let crate_path = flags
        .value("crate-path")
        .map(std::path::PathBuf::from)
        .or_else(|| config.as_ref().and_then(|c| c.crate_path.clone()));
    let corpus = flags.value("corpus");
    if crate_path.is_none() && corpus.is_none() {
        return fail(
            err,
            "nothing to check: pass --crate-path, set target.crate_path in the configuration, or pass --corpus",
        );
    }
    let seed = cli_seed.or(config.as_ref().map(|c| c.seed)).unwrap_or(0);

    let mut metadata = RunMetadata::new();
    metadata.seed = Some(seed);
    metadata.backend = Some(
        config
            .as_ref()
            .map(|c| c.backend)
            .unwrap_or(Backend::Groth16Bn254)
            .as_str()
            .to_owned(),
    );
    metadata
        .assumptions
        .insert("soroban_sdk".to_owned(), SOROBAN_SDK_VERSION.to_owned());
    metadata.assumptions.insert(
        "execution".to_owned(),
        "contracts run natively in the Soroban test environment, without the Wasm VM".to_owned(),
    );
    metadata
        .assumptions
        .insert("network".to_owned(), "disabled".to_owned());
    metadata.assumptions.insert(
        "host_functions".to_owned(),
        "BN254 host functions (CAP-74) are assumed to be available".to_owned(),
    );
    if let Some(path) = &config_path {
        metadata
            .assumptions
            .insert("config".to_owned(), path.clone());
    }

    let mut checks: Vec<CheckRecord> = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();
    let mut targets: Vec<String> = Vec::new();

    if let Some(path) = &crate_path {
        let analysis = match analyze_crate(path, &AnalyzeOptions::default()) {
            Ok(analysis) => analysis,
            Err(error) => return fail(err, error),
        };
        targets.push(path.display().to_string());
        metadata.assumptions.insert(
            "files_analysed".to_owned(),
            analysis.files_scanned.to_string(),
        );
        metadata.assumptions.insert(
            "verifier_call_sites_detected".to_owned(),
            analysis.detections.len().to_string(),
        );
        checks.extend(analysis.check_records());
        findings.extend(analysis.findings);
    }

    if let Some(config) = &config {
        if config.backend != Backend::Groth16Bn254 {
            match CheckRecord::unsupported(
                "backend-adapter",
                &["FR-03"],
                format!(
                    "no proof adapter is implemented for backend {}",
                    config.backend.as_str()
                ),
            ) {
                Ok(record) => checks.push(record),
                Err(error) => return fail(err, error),
            }
        } else if let Some(key_path) = &config.verifying_key {
            let bytes = match read_bounded(key_path) {
                Ok(bytes) => decode_key(bytes),
                Err(message) => return fail(err, message),
            };
            match check_verifying_key(
                &Groth16Bn254Adapter,
                &bytes,
                &key_path.display().to_string(),
                flags.value("deployed-fingerprint"),
            ) {
                Ok(output) => {
                    checks.extend(output.checks);
                    findings.extend(output.findings);
                    metadata.assumptions.extend(output.stats);
                }
                Err(error) => return fail(err, error),
            }
        }
    }

    if let Some(selection) = corpus {
        let ids: Vec<String> = if selection == "all" {
            match cases() {
                Ok(all) => all.into_iter().map(|c| c.id).collect(),
                Err(error) => return fail(err, error),
            }
        } else {
            vec![selection.to_owned()]
        };
        for id in ids {
            match run_case(&id, variant) {
                Ok(run) => {
                    for mut check in run.checks {
                        check.check_id = format!("{id}:{}", check.check_id);
                        checks.push(check);
                    }
                    findings.extend(run.findings);
                    targets.push(format!(
                        "corpus:{id}({})",
                        if variant == Variant::Vulnerable {
                            "vulnerable"
                        } else {
                            "fixed"
                        }
                    ));
                }
                Err(error) => return fail(err, error),
            }
        }
    } else {
        match CheckRecord::skipped(
            "runtime-campaigns",
            &[
                "FR-04", "FR-05", "FR-06", "FR-10", "FR-11", "FR-12", "FR-13", "FR-15", "FR-16",
                "FR-19",
            ],
            "no runtime target was supplied; use --corpus, or follow docs/HARNESS.md to run the library against your contract",
        ) {
            Ok(record) => checks.push(record),
            Err(error) => return fail(err, error),
        }
    }

    if flags.has("include-checklist") {
        findings.extend(checklist::findings());
    }
    metadata.target = Some(targets.join(", "));
    let mut report = Report::new(metadata);
    for check in checks {
        report.add_check(check);
    }
    for finding in findings {
        report.add_finding(finding);
    }

    let text = match render(&report, format) {
        Ok(text) => text,
        Err(message) => return fail(err, message),
    };
    if let Err(code) = emit(&text, flags.value("output"), out, err) {
        return code;
    }
    let failing = match fail_on {
        None => 0,
        Some(level) => report
            .findings
            .iter()
            .filter(|f| {
                matches!(
                    f.class,
                    FindingClass::ConfirmedRuntimeViolation
                        | FindingClass::StaticWarning
                        | FindingClass::HeuristicSuspicion
                ) && f.severity >= level
            })
            .count(),
    };
    i32::from(failing > 0)
}

fn report(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let flags = match args::parse(
        args,
        &["input", "format", "output"],
        &["checklist", "corpus-summary"],
    ) {
        Ok(flags) => flags,
        Err(message) => return fail(err, message),
    };
    let modes = [
        flags.value("input").is_some(),
        flags.has("checklist"),
        flags.has("corpus-summary"),
    ];
    if modes.iter().filter(|m| **m).count() != 1 {
        return fail(
            err,
            "choose exactly one of --input, --checklist or --corpus-summary",
        );
    }
    let text = if flags.has("checklist") {
        checklist::to_markdown()
    } else if flags.has("corpus-summary") {
        match summarize() {
            Ok(summary) => summary.to_markdown(),
            Err(error) => return fail(err, error),
        }
    } else {
        let path = flags.value("input").unwrap_or_default();
        let bytes = match read_bounded(Path::new(path)) {
            Ok(bytes) => bytes,
            Err(message) => return fail(err, message),
        };
        let json = match String::from_utf8(bytes) {
            Ok(json) => json,
            Err(_) => return fail(err, format!("{path}: report is not valid UTF-8")),
        };
        let parsed = match Report::from_json(&json) {
            Ok(parsed) => parsed,
            Err(error) => return fail(err, format!("{path}: {error}")),
        };
        match render(&parsed, flags.value("format").unwrap_or("md")) {
            Ok(text) => text,
            Err(message) => return fail(err, message),
        }
    };
    match emit(&text, flags.value("output"), out, err) {
        Ok(()) => 0,
        Err(code) => code,
    }
}
