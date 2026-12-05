use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

use soroban_zk_sentinel_cli::run;
use soroban_zk_sentinel_core::checklist;
use soroban_zk_sentinel_core::{CheckStatus, Config, Report};
use soroban_zk_sentinel_corpus::runner::material;
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;

const SAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/sample-registry"
);

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("zks-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }
    fn path(&self, name: &str) -> String {
        self.0.join(name).display().to_string()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cli(args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn help_version_and_unknown_commands() {
    let (code, out, _) = cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains("not an audit") && out.contains("EXIT CODES"));
    let (code, out, _) = cli(&["--version"]);
    assert_eq!((code, out.starts_with("zk-sentinel ")), (0, true));
    assert_eq!(cli(&[]).0, 2);
    let (code, _, err) = cli(&["frobnicate"]);
    assert_eq!(code, 2);
    assert!(err.contains("unknown command"));
}

#[test]
fn init_writes_a_valid_config_and_refuses_to_overwrite() {
    let t = Temp::new("init");
    let (code, out, _) = cli(&["init", "--dir", &t.path("")]);
    assert_eq!(code, 0, "{out}");
    let config = fs::read_to_string(t.path("zk-sentinel.toml")).unwrap();
    let parsed = Config::parse("zk-sentinel.toml", &config).unwrap();
    assert_eq!(parsed.public_inputs.len(), 4);
    let (code, _, err) = cli(&["init", "--dir", &t.path("")]);
    assert_eq!(code, 2);
    assert!(err.contains("already exists"));
    assert_eq!(cli(&["init", "--dir", &t.path(""), "--force"]).0, 0);
}

#[test]
fn init_fuzz_scaffolds_a_syntactically_valid_cargo_fuzz_target() {
    let t = Temp::new("fuzz");
    assert_eq!(cli(&["init", "--dir", &t.path(""), "--fuzz"]).0, 0);
    let target = fs::read_to_string(t.path("fuzz/fuzz_targets/verify_proof.rs")).unwrap();
    syn::parse_file(&target).unwrap();
    assert!(target.contains("fuzz_one") && target.contains("fuzz_target!"));
    let manifest = fs::read_to_string(t.path("fuzz/Cargo.toml")).unwrap();
    assert!(manifest.contains("libfuzzer-sys"));
}

#[test]
fn checking_the_sample_repository_reports_the_missing_auth_and_what_was_not_checked() {
    let (code, out, _) = cli(&["check", "--crate-path", SAMPLE]);
    assert_eq!(code, 1);
    assert!(out.contains("ZKS-LINT-MISSING-AUTH"));
    assert!(out.contains("not an audit"));
    assert!(out.contains("runtime-campaigns") && out.contains("skipped"));
    assert!(out.contains("src/lib.rs"));
}

#[test]
fn fail_on_controls_the_exit_code() {
    assert_eq!(
        cli(&["check", "--crate-path", SAMPLE, "--fail-on", "critical"]).0,
        0
    );
    assert_eq!(
        cli(&["check", "--crate-path", SAMPLE, "--fail-on", "never"]).0,
        0
    );
    assert_eq!(
        cli(&["check", "--crate-path", SAMPLE, "--fail-on", "low"]).0,
        1
    );
    assert_eq!(
        cli(&["check", "--crate-path", SAMPLE, "--fail-on", "bogus"]).0,
        2
    );
}

#[test]
fn json_and_sarif_outputs_parse_and_are_deterministic() {
    let (code, json, _) = cli(&["check", "--crate-path", SAMPLE, "--format", "json"]);
    assert_eq!(code, 1);
    let report = Report::from_json(&json).unwrap();
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.rule_id == "ZKS-LINT-MISSING-AUTH")
    );
    let (_, sarif, _) = cli(&["check", "--crate-path", SAMPLE, "--format", "sarif"]);
    let value: serde_json::Value = serde_json::from_str(&sarif).unwrap();
    assert_eq!(value["version"], "2.1.0");
    assert_eq!(
        cli(&["check", "--crate-path", SAMPLE, "--format", "json"]).1,
        json
    );
    assert_eq!(
        cli(&["check", "--crate-path", SAMPLE, "--format", "xml"]).0,
        2
    );
}

#[test]
fn nothing_to_check_is_a_usage_error() {
    let t = Temp::new("nothing");
    let (code, _, err) = cli(&["check", "--config", &t.path("missing.toml")]);
    assert_eq!(code, 2);
    assert!(err.contains("missing.toml"));
    let (code, _, err) = cli(&["check"]);
    assert_eq!(code, 2);
    assert!(err.contains("nothing to check"));
}

#[test]
fn corpus_cases_run_through_the_cli() {
    let (code, out, _) = cli(&["check", "--corpus", "ZKS-C020", "--variant", "fixed"]);
    assert_eq!(code, 0);
    assert!(!out.to_lowercase().contains("secure"));
    assert!(!out.to_lowercase().contains("audited"));
    let (code, out, _) = cli(&["check", "--corpus", "ZKS-C020"]);
    assert_eq!(code, 1);
    assert!(out.contains("ZKS-LINT-MISSING-AUTH") && out.contains("corpus:ZKS-C020(vulnerable)"));
    assert_eq!(cli(&["check", "--corpus", "ZKS-C999"]).0, 2);
}

#[test]
fn a_runtime_corpus_case_reports_runtime_findings() {
    let (code, out, _) = cli(&["check", "--corpus", "ZKS-C003", "--format", "json"]);
    assert_eq!(code, 1);
    let report = Report::from_json(&out).unwrap();
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.rule_id == "ZKS-INPUT-NONCANONICAL-ACCEPTED")
    );
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.check_id.starts_with("ZKS-C003:"))
    );
}

fn clean_crate(t: &Temp) -> String {
    fs::create_dir_all(t.0.join("clean/src")).unwrap();
    fs::write(
        t.0.join("clean/src/lib.rs"),
        "pub fn add(a: u32, b: u32) -> u32 { a.wrapping_add(b) }\n",
    )
    .unwrap();
    t.path("clean")
}

#[test]
fn verifying_key_files_are_compared_with_the_deployed_fingerprint_in_raw_and_hex_form() {
    use soroban_zk_sentinel_core::adapter::ProofAdapter;
    let t = Temp::new("vk");
    let crate_dir = clean_crate(&t);
    let key = material().unwrap().setup.vk_bytes.clone();
    let fingerprint = Groth16Bn254Adapter.vk_fingerprint(&key).unwrap();
    fs::write(t.path("vk.bin"), &key).unwrap();
    let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
    fs::write(t.path("vk.hex"), format!("{hex}\n")).unwrap();
    for file in ["vk.bin", "vk.hex"] {
        let config = format!(
            "[verifier]\nbackend = \"groth16-bn254\"\nverifying_key = \"{}\"\n",
            t.path(file)
        );
        fs::write(t.path("zk.toml"), config).unwrap();
        let base = [
            "check",
            "--config",
            &t.path("zk.toml"),
            "--crate-path",
            &crate_dir,
            "--format",
            "json",
        ];
        let mut matching = base.to_vec();
        matching.extend(["--deployed-fingerprint", &fingerprint]);
        let (code, out, _) = cli(&matching);
        assert_eq!(code, 0, "{file}: {out}");
        let other = "0".repeat(64);
        let mut mismatching = base.to_vec();
        mismatching.extend(["--deployed-fingerprint", &other]);
        let (code, out, _) = cli(&mismatching);
        assert_eq!(code, 1, "{file}");
        assert!(
            out.contains("ZKS-VK-MISMATCH") && out.contains(&fingerprint) && out.contains(&other)
        );
    }
    let (code, _, err) = cli(&[
        "check",
        "--crate-path",
        &crate_dir,
        "--deployed-fingerprint",
        "abc",
    ]);
    assert_eq!(code, 2);
    assert!(err.contains("64 hexadecimal"));
}

#[test]
fn backends_without_an_adapter_are_recorded_as_unsupported() {
    let t = Temp::new("backend");
    let crate_dir = clean_crate(&t);
    fs::write(t.path("zk.toml"), "[verifier]\nbackend = \"ultrahonk\"\n").unwrap();
    let (code, out, _) = cli(&[
        "check",
        "--config",
        &t.path("zk.toml"),
        "--crate-path",
        &crate_dir,
        "--format",
        "json",
    ]);
    assert_eq!(code, 0);
    let report = Report::from_json(&out).unwrap();
    let record = report
        .checks
        .iter()
        .find(|c| c.check_id == "backend-adapter")
        .unwrap();
    assert_eq!(record.status, CheckStatus::Unsupported);
    assert!(record.reason.as_deref().unwrap().contains("ultrahonk"));
}

#[test]
fn a_bad_config_reports_file_line_and_column() {
    let t = Temp::new("badconfig");
    fs::write(t.path("zk.toml"), "[verifier]\nbackend = \"plonk\"\n").unwrap();
    let (code, _, err) = cli(&[
        "check",
        "--config",
        &t.path("zk.toml"),
        "--crate-path",
        SAMPLE,
    ]);
    assert_eq!(code, 2);
    assert!(err.contains("zk.toml:2:11"), "{err}");
}

#[test]
fn report_rerenders_a_saved_json_report_in_other_formats() {
    let t = Temp::new("report");
    let saved = t.path("report.json");
    let (code, _, _) = cli(&[
        "check",
        "--crate-path",
        SAMPLE,
        "--format",
        "json",
        "--output",
        &saved,
    ]);
    assert_eq!(code, 1);
    let (code, md, _) = cli(&["report", "--input", &saved]);
    assert_eq!(code, 0);
    assert!(md.contains("ZKS-LINT-MISSING-AUTH") && md.contains("not an audit"));
    let (code, sarif, _) = cli(&["report", "--input", &saved, "--format", "sarif"]);
    assert_eq!(code, 0);
    assert!(sarif.contains("\"2.1.0\""));
    assert_eq!(cli(&["report", "--input", &t.path("missing.json")]).0, 2);
    fs::write(t.path("bad.json"), "{not json").unwrap();
    assert_eq!(cli(&["report", "--input", &t.path("bad.json")]).0, 2);
}

#[test]
fn report_modes_are_exclusive_and_the_checklist_matches_the_published_document() {
    let (code, out, _) = cli(&["report", "--checklist"]);
    assert_eq!(code, 0);
    assert_eq!(out, checklist::to_markdown());
    assert_eq!(cli(&["report"]).0, 2);
    assert_eq!(cli(&["report", "--checklist", "--corpus-summary"]).0, 2);
}

#[test]
fn include_checklist_adds_manual_items_without_changing_the_exit_code() {
    let t = Temp::new("checklist");
    let crate_dir = clean_crate(&t);
    let (code, out, _) = cli(&[
        "check",
        "--crate-path",
        &crate_dir,
        "--include-checklist",
        "--format",
        "json",
    ]);
    assert_eq!(code, 0);
    let report = Report::from_json(&out).unwrap();
    assert_eq!(report.findings.len(), checklist::CHECKLIST.len());
}

#[test]
fn malformed_options_are_usage_errors() {
    for args in [
        vec!["check", "--crate-path"],
        vec!["check", "--crate-path", SAMPLE, "--crate-path", SAMPLE],
        vec!["check", "--nope"],
        vec!["check", "stray"],
        vec!["check", "--crate-path", SAMPLE, "--seed", "x"],
        vec!["check", "--crate-path", SAMPLE, "--variant", "both"],
        vec!["init", "--force", "--force"],
    ] {
        assert_eq!(cli(&args).0, 2, "{args:?}");
    }
}

#[test]
fn output_files_are_written_and_announced() {
    let t = Temp::new("output");
    let path = t.path("out.md");
    let (code, out, _) = cli(&["check", "--crate-path", SAMPLE, "--output", &path]);
    assert_eq!(code, 1);
    assert!(out.contains("report written to"));
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains("ZKS-LINT-MISSING-AUTH")
    );
    assert_eq!(
        cli(&[
            "check",
            "--crate-path",
            SAMPLE,
            "--output",
            &t.path("no/such/dir/x.md")
        ])
        .0,
        2
    );
}

#[test]
fn the_binary_runs_end_to_end_within_the_ten_minute_first_report_budget() {
    let binary = env!("CARGO_BIN_EXE_zk-sentinel");
    let version = Command::new(binary).arg("--version").output().unwrap();
    assert!(version.status.success());
    let start = Instant::now();
    let run = Command::new(binary)
        .args(["check", "--crate-path", SAMPLE])
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&run.stdout).contains("ZKS-LINT-MISSING-AUTH"));
    assert!(start.elapsed().as_secs() < 60);
}
