use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use soroban_zk_sentinel_core::{Confidence, Finding, FindingClass, Location, Severity, VulnClass};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Attribute, Expr, ExprCall, ExprIndex, ExprMethodCall, ExprPath, FnArg, ImplItemFn, ItemImpl,
    ItemMod, Local, Pat, Stmt, Type, Visibility,
};

pub const RULE_MISSING_AUTH: &str = "ZKS-LINT-MISSING-AUTH";
pub const RULE_UNCHECKED_VERIFY: &str = "ZKS-LINT-UNCHECKED-VERIFY";
pub const RULE_PANIC_ON_INPUT: &str = "ZKS-LINT-PANIC-ON-INPUT";
pub const RULE_UNUSED_PUBLIC_INPUT: &str = "ZKS-LINT-UNUSED-PUBLIC-INPUT";

const ADMIN_FUNCTION_NAMES: [&str; 11] = [
    "set_vk",
    "set_verifying_key",
    "update_vk",
    "update_verification_key",
    "set_verifier",
    "upgrade",
    "set_admin",
    "transfer_admin",
    "update_admin",
    "set_key",
    "change_key",
];
const ADMIN_KEY_WORDS: [&str; 7] = [
    "vk",
    "verifyingkey",
    "verifying_key",
    "admin",
    "verifier",
    "owner",
    "fingerprint",
];
const PUBLIC_INPUT_NAMES: [&str; 6] = [
    "public_inputs",
    "pub_signals",
    "public_signals",
    "pub_inputs",
    "inputs",
    "signals",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LintError {
    Parse {
        path: String,
        line: usize,
        column: usize,
        message: String,
    },
    TooLarge {
        path: String,
        limit: usize,
        actual: usize,
    },
    Io {
        path: String,
        message: String,
    },
    TooManyFiles {
        limit: usize,
    },
    TooDeep {
        path: String,
        limit: usize,
    },
}

impl fmt::Display for LintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LintError::Parse {
                path,
                line,
                column,
                message,
            } => {
                write!(f, "{path}:{line}:{column}: {message}")
            }
            LintError::TooLarge {
                path,
                limit,
                actual,
            } => {
                write!(f, "{path}: {actual} bytes exceeds the {limit} byte limit")
            }
            LintError::Io { path, message } => write!(f, "{path}: {message}"),
            LintError::TooManyFiles { limit } => write!(f, "more than {limit} source files"),
            LintError::TooDeep { path, limit } => {
                write!(f, "{path}: nesting deeper than {limit} levels")
            }
        }
    }
}

impl std::error::Error for LintError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DetectionKind {
    ContractImpl,
    VerifierEntrypoint,
    VerifierCall,
    PairingCheck,
    Bn254Usage,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Detection {
    pub kind: DetectionKind,
    pub file: String,
    pub line: u32,
    pub name: String,
}

#[derive(Debug, Default)]
pub struct Analysis {
    pub findings: Vec<Finding>,
    pub detections: Vec<Detection>,
}

fn has_cfg_test(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .any(|a| a.path().is_ident("cfg") && a.meta.to_token_stream().to_string().contains("test"))
}

fn is_contractimpl(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path()
            .segments
            .last()
            .is_some_and(|s| s.ident == "contractimpl")
    })
}

fn is_verify_like(name: &str) -> bool {
    name.starts_with("verify") || name.starts_with("try_verify") || name == "pairing_check"
}

fn loc(path: &str, span: proc_macro2::Span) -> Location {
    let start = span.start();
    Location {
        file: path.to_owned(),
        line: Some(start.line as u32),
        column: Some(start.column as u32 + 1),
    }
}

fn static_finding(
    rule: &str,
    class: VulnClass,
    (severity, confidence): (Severity, Confidence),
    (title, description, fix): (String, &str, &str),
    location: Location,
) -> Finding {
    Finding::new(
        rule,
        FindingClass::StaticWarning,
        severity,
        confidence,
        title,
        description,
    )
    .with_requirements(&["FR-22"])
    .with_vulnerability_class(class.slug())
    .with_location(location)
    .with_fix_hint(fix)
}

fn collect_idents(tokens: TokenStream, out: &mut BTreeSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Ident(ident) => {
                out.insert(ident.to_string());
            }
            TokenTree::Group(group) => collect_idents(group.stream(), out),
            _ => {}
        }
    }
}

fn expr_idents(expr: &Expr) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    collect_idents(expr.to_token_stream(), &mut out);
    out
}

struct FileVisitor<'a> {
    path: &'a str,
    findings: Vec<Finding>,
    detections: Vec<Detection>,
}

impl FileVisitor<'_> {
    fn detect(&mut self, kind: DetectionKind, span: proc_macro2::Span, name: &str) {
        self.detections.push(Detection {
            kind,
            file: self.path.to_owned(),
            line: span.start().line as u32,
            name: name.to_owned(),
        });
    }

    fn dropped_verify(&mut self, expr: &Expr) {
        let mut current = expr;
        loop {
            match current {
                Expr::Try(t) => current = &t.expr,
                Expr::Paren(p) => current = &p.expr,
                Expr::MethodCall(m)
                    if matches!(m.method.to_string().as_str(), "unwrap" | "expect") =>
                {
                    current = &m.receiver;
                }
                _ => break,
            }
        }
        let (name, span) = match current {
            Expr::MethodCall(m) => (m.method.to_string(), m.method.span()),
            Expr::Call(c) => match &*c.func {
                Expr::Path(p) => match p.path.segments.last() {
                    Some(seg) => (seg.ident.to_string(), seg.ident.span()),
                    None => return,
                },
                _ => return,
            },
            _ => return,
        };
        if is_verify_like(&name) {
            self.findings.push(static_finding(
RULE_UNCHECKED_VERIFY,
VulnClass::UnboundProof,
(Severity::Critical, Confidence::Medium),
(format!("Result of `{name}` is discarded"), "The boolean result of a proof or pairing verification is dropped, so a failed verification does not stop the operation.", "Branch on the verification result and return an error when it is false."),
loc(self.path, span),
));
        }
    }

    fn analyze_entry(&mut self, function: &ImplItemFn) {
        let name = function.sig.ident.to_string();
        if name == "__constructor" {
            return;
        }
        let mut tainted: BTreeSet<String> = BTreeSet::new();
        let mut inputs: Vec<(String, proc_macro2::Span)> = Vec::new();
        for arg in &function.sig.inputs {
            if let FnArg::Typed(typed) = arg
                && let Pat::Ident(ident) = &*typed.pat
            {
                let is_env = matches!(&*typed.ty, Type::Path(p)
                    if p.path.segments.last().is_some_and(|s| s.ident == "Env"));
                if !is_env {
                    tainted.insert(ident.ident.to_string());
                    inputs.push((ident.ident.to_string(), ident.ident.span()));
                }
            }
        }
        let mut scan = BodyScan {
            tainted,
            uses: BTreeMap::new(),
            len_uses: BTreeMap::new(),
            panics: Vec::new(),
            admin_write: false,
            has_auth: false,
        };
        scan.visit_block(&function.block);

        let admin_named = ADMIN_FUNCTION_NAMES.contains(&name.as_str());
        if (admin_named || scan.admin_write) && !scan.has_auth {
            self.findings.push(static_finding(
RULE_MISSING_AUTH,
VulnClass::PrivilegedKeyChange,
(Severity::High, Confidence::Medium),
(format!("`{name}` changes privileged state without require_auth"), "An entrypoint that changes the verifying key, verifier, or admin does not authorise the caller, so anyone may call it.", "Call require_auth on the stored admin address before changing privileged state."),
loc(self.path, function.sig.ident.span()),
));
        }
        for (span, what) in scan.panics {
            self.findings.push(static_finding(
RULE_PANIC_ON_INPUT,
VulnClass::MalformedCurveData,
(Severity::Medium, Confidence::Low),
(format!("`{name}` can panic on attacker-controlled input ({what})"), "A value derived from a function argument is unwrapped or indexed without a bounds check, so malformed input aborts the call with an untyped panic instead of a typed error.", "Validate lengths and return a contracterror instead of calling unwrap, expect, or indexing directly."),
loc(self.path, span),
));
        }
        for (input, span) in inputs {
            if !PUBLIC_INPUT_NAMES.contains(&input.as_str()) {
                continue;
            }
            let used = scan.uses.get(&input).copied().unwrap_or(0);
            if used == 0 {
                self.findings.push(static_finding(
RULE_UNUSED_PUBLIC_INPUT,
VulnClass::UnusedPublicInput,
(Severity::High, Confidence::Medium),
(format!("Public input parameter `{input}` of `{name}` is not used beyond its length"), "The declared public inputs are never read, so the verified statement does not depend on them and a proof can be reused with different values.", "Feed every declared public input into the verification equation."),
loc(self.path, span),
));
            }
        }
    }
}

struct BodyScan {
    tainted: BTreeSet<String>,
    uses: BTreeMap<String, usize>,
    len_uses: BTreeMap<String, usize>,
    panics: Vec<(proc_macro2::Span, String)>,
    admin_write: bool,
    has_auth: bool,
}

impl<'ast> Visit<'ast> for BodyScan {
    fn visit_local(&mut self, local: &'ast Local) {
        if let (Pat::Ident(ident), Some(init)) = (&local.pat, &local.init)
            && !expr_idents(&init.expr).is_disjoint(&self.tainted)
        {
            self.tainted.insert(ident.ident.to_string());
        } else if let (Pat::Type(pt), Some(init)) = (&local.pat, &local.init)
            && let Pat::Ident(ident) = &*pt.pat
            && !expr_idents(&init.expr).is_disjoint(&self.tainted)
        {
            self.tainted.insert(ident.ident.to_string());
        }
        visit::visit_local(self, local);
    }

    fn visit_expr_path(&mut self, path: &'ast ExprPath) {
        if let Some(ident) = path.path.get_ident() {
            *self.uses.entry(ident.to_string()).or_insert(0) += 1;
        }
        visit::visit_expr_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let mut idents = BTreeSet::new();
        collect_idents(mac.tokens.clone(), &mut idents);
        for ident in idents {
            *self.uses.entry(ident).or_insert(0) += 1;
        }
        visit::visit_macro(self, mac);
    }

    fn visit_expr_index(&mut self, index: &'ast ExprIndex) {
        if !expr_idents(&index.expr).is_disjoint(&self.tainted) {
            self.panics
                .push((index.span(), "unchecked indexing".to_owned()));
        }
        visit::visit_expr_index(self, index);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let method = call.method.to_string();
        if method == "len"
            && let Expr::Path(p) = &*call.receiver
            && let Some(ident) = p.path.get_ident()
        {
            *self.len_uses.entry(ident.to_string()).or_insert(0) += 1;
            for arg in &call.args {
                self.visit_expr(arg);
            }
            return;
        }
        if matches!(method.as_str(), "unwrap" | "expect")
            && !expr_idents(&call.receiver).is_disjoint(&self.tainted)
        {
            self.panics
                .push((call.method.span(), format!("`{method}`")));
        }
        if matches!(method.as_str(), "require_auth" | "require_auth_for_args") {
            self.has_auth = true;
        }
        if method == "set"
            && let Some(first) = call.args.first()
        {
            let key = first
                .to_token_stream()
                .to_string()
                .to_lowercase()
                .replace(' ', "");
            if ADMIN_KEY_WORDS.iter().any(|word| key.contains(word)) {
                self.admin_write = true;
            }
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(p) = &*call.func
            && p.path
                .segments
                .last()
                .is_some_and(|s| s.ident == "require_auth")
        {
            self.has_auth = true;
        }
        visit::visit_expr_call(self, call);
    }
}

impl<'ast> Visit<'ast> for FileVisitor<'_> {
    fn visit_item_mod(&mut self, module: &'ast ItemMod) {
        if has_cfg_test(&module.attrs) {
            return;
        }
        visit::visit_item_mod(self, module);
    }

    fn visit_item_impl(&mut self, item: &'ast ItemImpl) {
        if has_cfg_test(&item.attrs) {
            return;
        }
        if is_contractimpl(&item.attrs) {
            let name = item.self_ty.to_token_stream().to_string();
            self.detect(DetectionKind::ContractImpl, item.span(), &name);
            for member in &item.items {
                if let syn::ImplItem::Fn(function) = member
                    && matches!(function.vis, Visibility::Public(_))
                    && !has_cfg_test(&function.attrs)
                {
                    let fn_name = function.sig.ident.to_string();
                    if is_verify_like(&fn_name) {
                        self.detect(
                            DetectionKind::VerifierEntrypoint,
                            function.sig.ident.span(),
                            &fn_name,
                        );
                    }
                    self.analyze_entry(function);
                }
            }
        }
        visit::visit_item_impl(self, item);
    }

    fn visit_stmt(&mut self, stmt: &'ast Stmt) {
        match stmt {
            Stmt::Expr(expr, Some(_)) => self.dropped_verify(expr),
            Stmt::Local(local) if matches!(local.pat, Pat::Wild(_)) => {
                if let Some(init) = &local.init {
                    self.dropped_verify(&init.expr);
                }
            }
            _ => {}
        }
        visit::visit_stmt(self, stmt);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let name = call.method.to_string();
        if name == "pairing_check" {
            self.detect(DetectionKind::PairingCheck, call.method.span(), &name);
        } else if name == "bn254" {
            self.detect(DetectionKind::Bn254Usage, call.method.span(), &name);
        } else if is_verify_like(&name) {
            self.detect(DetectionKind::VerifierCall, call.method.span(), &name);
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(p) = &*call.func
            && let Some(seg) = p.path.segments.last()
            && is_verify_like(&seg.ident.to_string())
        {
            self.detect(
                DetectionKind::VerifierCall,
                seg.ident.span(),
                &seg.ident.to_string(),
            );
        }
        visit::visit_expr_call(self, call);
    }
}

pub const MAX_NESTING_DEPTH: usize = 96;
const ANALYSIS_STACK_BYTES: usize = 32 * 1024 * 1024;

fn nesting_depth(source: &str) -> usize {
    let mut depth = 0usize;
    let mut max = 0usize;
    for byte in source.bytes() {
        match byte {
            b'(' | b'[' | b'{' => {
                depth += 1;
                max = max.max(depth);
            }
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    max
}

pub fn analyze_source(path: &str, source: &str) -> Result<Analysis, LintError> {
    if nesting_depth(source) > MAX_NESTING_DEPTH {
        return Err(LintError::TooDeep {
            path: path.to_owned(),
            limit: MAX_NESTING_DEPTH,
        });
    }
    std::thread::scope(|scope| {
        let handle = std::thread::Builder::new()
            .stack_size(ANALYSIS_STACK_BYTES)
            .spawn_scoped(scope, || analyze_source_inner(path, source));
        match handle {
            Ok(handle) => handle.join().unwrap_or_else(|_| {
                Err(LintError::Io {
                    path: path.to_owned(),
                    message: "analysis aborted".to_owned(),
                })
            }),
            Err(e) => Err(LintError::Io {
                path: path.to_owned(),
                message: e.to_string(),
            }),
        }
    })
}

fn analyze_source_inner(path: &str, source: &str) -> Result<Analysis, LintError> {
    let file = syn::parse_file(source).map_err(|e| {
        let start = e.span().start();
        LintError::Parse {
            path: path.to_owned(),
            line: start.line,
            column: start.column + 1,
            message: e.to_string(),
        }
    })?;
    let mut visitor = FileVisitor {
        path,
        findings: Vec::new(),
        detections: Vec::new(),
    };
    visitor.visit_file(&file);
    let mut findings = visitor.findings;
    findings.sort_by(|a, b| {
        let key = |f: &Finding| {
            (
                f.location
                    .as_ref()
                    .map(|l| (l.file.clone(), l.line, l.column)),
                f.rule_id.clone(),
                f.title.clone(),
            )
        };
        key(a).cmp(&key(b))
    });
    let mut detections = visitor.detections;
    detections.sort();
    detections.dedup();
    Ok(Analysis {
        findings,
        detections,
    })
}
