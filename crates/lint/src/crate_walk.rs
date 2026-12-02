use std::fs;
use std::path::{Path, PathBuf};

use soroban_zk_sentinel_core::{CheckRecord, Finding};

use crate::analysis::{Detection, LintError, analyze_source};

pub const CHECK_MISSING_AUTH: &str = "lint-missing-auth";
pub const CHECK_UNCHECKED_VERIFY: &str = "lint-unchecked-verify";
pub const CHECK_PANIC_ON_INPUT: &str = "lint-panic-on-input";
pub const CHECK_UNUSED_PUBLIC_INPUT: &str = "lint-unused-public-input";
pub const CHECK_DETECTION: &str = "verifier-call-detection";

const SKIPPED_DIRECTORIES: [&str; 5] = ["target", ".git", "node_modules", "tests", "benches"];

#[derive(Debug, Clone, Copy)]
pub struct AnalyzeOptions {
    pub max_files: usize,
    pub max_file_bytes: usize,
}

impl Default for AnalyzeOptions {
    fn default() -> Self {
        AnalyzeOptions {
            max_files: 2000,
            max_file_bytes: 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFile {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Default)]
pub struct CrateAnalysis {
    pub findings: Vec<Finding>,
    pub detections: Vec<Detection>,
    pub files_scanned: usize,
    pub skipped: Vec<SkippedFile>,
}

impl CrateAnalysis {
    pub fn check_records(&self) -> Vec<CheckRecord> {
        let rules = [
            (CHECK_MISSING_AUTH, "FR-22"),
            (CHECK_UNCHECKED_VERIFY, "FR-22"),
            (CHECK_PANIC_ON_INPUT, "FR-22"),
            (CHECK_UNUSED_PUBLIC_INPUT, "FR-22"),
            (CHECK_DETECTION, "FR-01"),
        ];
        let mut records = Vec::new();
        for (id, fr) in rules {
            if self.files_scanned == 0 {
                if let Ok(record) =
                    CheckRecord::skipped(id, &[fr], "no Rust source files were analysed")
                {
                    records.push(record);
                }
            } else {
                records.push(CheckRecord::executed(id, &[fr]));
            }
        }
        for skipped in &self.skipped {
            if let Ok(record) = CheckRecord::skipped(
                format!("lint-file:{}", skipped.path),
                &["FR-22"],
                skipped.reason.clone(),
            ) {
                records.push(record);
            }
        }
        records
    }
}

fn collect(
    directory: &Path,
    options: &AnalyzeOptions,
    files: &mut Vec<PathBuf>,
) -> Result<(), LintError> {
    let io = |e: std::io::Error| LintError::Io {
        path: directory.display().to_string(),
        message: e.to_string(),
    };
    let mut entries: Vec<_> = fs::read_dir(directory)
        .map_err(io)?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                continue;
            }
            collect(&path, options, files)?;
        } else if meta.is_file() && path.extension().is_some_and(|e| e == "rs") {
            if files.len() >= options.max_files {
                return Err(LintError::TooManyFiles {
                    limit: options.max_files,
                });
            }
            files.push(path);
        }
    }
    Ok(())
}

pub fn analyze_crate(root: &Path, options: &AnalyzeOptions) -> Result<CrateAnalysis, LintError> {
    let source_root = if root.join("src").is_dir() {
        root.join("src")
    } else {
        root.to_path_buf()
    };
    let mut files = Vec::new();
    collect(&source_root, options, &mut files)?;
    let mut result = CrateAnalysis::default();
    for file in files {
        let relative = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        let size = fs::metadata(&file).map(|m| m.len() as usize).unwrap_or(0);
        if size > options.max_file_bytes {
            result.skipped.push(SkippedFile {
                path: relative,
                reason: format!(
                    "file is {size} bytes, over the {} byte limit",
                    options.max_file_bytes
                ),
            });
            continue;
        }
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) => {
                result.skipped.push(SkippedFile {
                    path: relative,
                    reason: e.to_string(),
                });
                continue;
            }
        };
        match analyze_source(&relative, &text) {
            Ok(analysis) => {
                result.files_scanned += 1;
                result.findings.extend(analysis.findings);
                result.detections.extend(analysis.detections);
            }
            Err(error) => result.skipped.push(SkippedFile {
                path: relative,
                reason: error.to_string(),
            }),
        }
    }
    result.detections.sort();
    Ok(result)
}
