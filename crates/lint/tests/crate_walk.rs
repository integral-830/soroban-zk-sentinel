use std::fs;
use std::path::PathBuf;

use soroban_zk_sentinel_core::CheckStatus;
use soroban_zk_sentinel_lint::{AnalyzeOptions, LintError, RULE_UNCHECKED_VERIFY, analyze_crate};

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("zks-lint-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }
    fn write(&self, relative: &str, text: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const BAD: &str = "fn helper(c: &Client) { c.verify(&p, &i); }\n";

#[test]
fn findings_use_crate_relative_paths_and_skip_target_tests_and_git() {
    let t = Temp::new("paths");
    t.write("src/lib.rs", BAD);
    t.write("src/nested/mod.rs", BAD);
    t.write("src/target/gen.rs", BAD);
    t.write("target/debug/x.rs", BAD);
    t.write("tests/it.rs", BAD);
    let analysis = analyze_crate(&t.0, &AnalyzeOptions::default()).unwrap();
    let files: Vec<_> = analysis
        .findings
        .iter()
        .map(|f| f.location.as_ref().unwrap().file.clone())
        .collect();
    assert_eq!(files, vec!["src/lib.rs", "src/nested/mod.rs"]);
    assert!(
        analysis
            .findings
            .iter()
            .all(|f| f.rule_id == RULE_UNCHECKED_VERIFY)
    );
    assert_eq!(analysis.files_scanned, 2);
}

#[test]
fn a_directory_without_src_is_scanned_from_its_root() {
    let t = Temp::new("nosrc");
    t.write("contract.rs", BAD);
    assert_eq!(
        analyze_crate(&t.0, &AnalyzeOptions::default())
            .unwrap()
            .findings
            .len(),
        1
    );
}

#[test]
fn unparsable_and_oversized_files_are_recorded_as_skipped_not_dropped() {
    let t = Temp::new("skipped");
    t.write("src/ok.rs", BAD);
    t.write("src/broken.rs", "fn x( {");
    t.write("src/huge.rs", &"// padding\n".repeat(200));
    let options = AnalyzeOptions {
        max_files: 100,
        max_file_bytes: 500,
    };
    let analysis = analyze_crate(&t.0, &options).unwrap();
    assert_eq!(analysis.files_scanned, 1);
    let skipped: Vec<_> = analysis.skipped.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(skipped, vec!["src/broken.rs", "src/huge.rs"]);
    let records = analysis.check_records();
    let skipped_records = records
        .iter()
        .filter(|r| r.status == CheckStatus::Skipped)
        .count();
    assert_eq!(skipped_records, 2);
    assert!(
        records
            .iter()
            .any(|r| r.check_id == "lint-file:src/broken.rs")
    );
}

#[test]
fn the_file_count_is_bounded() {
    let t = Temp::new("many");
    for i in 0..5 {
        t.write(&format!("src/f{i}.rs"), "fn a() {}\n");
    }
    let options = AnalyzeOptions {
        max_files: 3,
        max_file_bytes: 1000,
    };
    assert!(matches!(
        analyze_crate(&t.0, &options),
        Err(LintError::TooManyFiles { limit: 3 })
    ));
}

#[cfg(unix)]
#[test]
fn symlinks_are_not_followed() {
    let t = Temp::new("symlink");
    t.write("src/lib.rs", "fn a() {}\n");
    t.write("outside/evil.rs", BAD);
    std::os::unix::fs::symlink(t.0.join("outside"), t.0.join("src/link")).unwrap();
    std::os::unix::fs::symlink(t.0.join("outside/evil.rs"), t.0.join("src/evil.rs")).unwrap();
    let analysis = analyze_crate(&t.0, &AnalyzeOptions::default()).unwrap();
    assert!(analysis.findings.is_empty());
    assert_eq!(analysis.files_scanned, 1);
}

#[test]
fn an_empty_directory_records_skipped_checks_instead_of_a_clean_result() {
    let t = Temp::new("empty");
    let analysis = analyze_crate(&t.0, &AnalyzeOptions::default()).unwrap();
    assert_eq!(analysis.files_scanned, 0);
    assert!(
        analysis
            .check_records()
            .iter()
            .all(|r| r.status == CheckStatus::Skipped)
    );
}

#[test]
fn a_missing_directory_is_an_error() {
    let missing = std::env::temp_dir().join("zks-lint-does-not-exist-xyz");
    assert!(matches!(
        analyze_crate(&missing, &AnalyzeOptions::default()),
        Err(LintError::Io { .. })
    ));
}

#[test]
fn analysis_is_deterministic() {
    let t = Temp::new("det");
    t.write("src/b.rs", BAD);
    t.write("src/a.rs", BAD);
    let a = analyze_crate(&t.0, &AnalyzeOptions::default()).unwrap();
    let b = analyze_crate(&t.0, &AnalyzeOptions::default()).unwrap();
    assert_eq!(a.findings, b.findings);
    assert_eq!(a.detections, b.detections);
}
