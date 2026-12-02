mod analysis;
mod crate_walk;

pub use analysis::{
    Analysis, Detection, DetectionKind, LintError, MAX_NESTING_DEPTH, RULE_MISSING_AUTH,
    RULE_PANIC_ON_INPUT, RULE_UNCHECKED_VERIFY, RULE_UNUSED_PUBLIC_INPUT, analyze_source,
};
pub use crate_walk::{
    AnalyzeOptions, CHECK_DETECTION, CHECK_MISSING_AUTH, CHECK_PANIC_ON_INPUT,
    CHECK_UNCHECKED_VERIFY, CHECK_UNUSED_PUBLIC_INPUT, CrateAnalysis, SkippedFile, analyze_crate,
};
