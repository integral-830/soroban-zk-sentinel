use crate::finding::{Confidence, Finding, FindingClass, Severity};
use crate::taxonomy::VulnClass;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChecklistItem {
    pub id: &'static str,
    pub class: VulnClass,
    pub question: &'static str,
    pub kit_checks: &'static [&'static str],
    pub manual_step: Option<&'static str>,
}

pub const CHECKLIST: [ChecklistItem; 22] = [
    ChecklistItem {
        id: "CL-01",
        class: VulnClass::PublicInputRange,
        question: "Does the verifier reject every public input that is not below the scalar field modulus?",
        kit_checks: &["ZKS-INPUT-NONCANONICAL-ACCEPTED"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-02",
        class: VulnClass::PublicInputRange,
        question: "Are withdrawal amounts strictly positive?",
        kit_checks: &["ZKS-AMOUNT-NONPOSITIVE-ACCEPTED"],
        manual_step: Some("Confirm an upper bound against the token supply and decimals."),
    },
    ChecklistItem {
        id: "CL-03",
        class: VulnClass::NullifierReuseAliasing,
        question: "Is a nullifier accepted at most once?",
        kit_checks: &["ZKS-NULLIFIER-REUSE"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-04",
        class: VulnClass::NullifierReuseAliasing,
        question: "Are nullifiers required to be canonical before they are compared or stored?",
        kit_checks: &["ZKS-NULLIFIER-ALIAS-ACCEPTED"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-05",
        class: VulnClass::NullifierReuseAliasing,
        question: "Is the nullifier derivation domain-separated per pool and per note in the circuit?",
        kit_checks: &[],
        manual_step: Some(
            "Review the circuit: the contract tests cannot see how the nullifier is derived.",
        ),
    },
    ChecklistItem {
        id: "CL-06",
        class: VulnClass::NonAtomicStateUpdate,
        question: "Does a withdrawal that fails leave all pool state unchanged?",
        kit_checks: &["ZKS-NULLIFIER-BURNED-BY-FAILURE"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-07",
        class: VulnClass::NonAtomicStateUpdate,
        question: "If the payout step fails, is the whole withdrawal reverted including the nullifier write?",
        kit_checks: &["ZKS-NULLIFIER-BURNED-BY-FAILURE"],
        manual_step: Some(
            "Provide a payout failure hook to the target so the check can run; otherwise review every external call after a state write.",
        ),
    },
    ChecklistItem {
        id: "CL-08",
        class: VulnClass::RootHandling,
        question: "Are roots that the pool never recorded rejected?",
        kit_checks: &["ZKS-ROOT-UNKNOWN-ACCEPTED"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-09",
        class: VulnClass::RootHandling,
        question: "Is the stale-root window explicit, bounded and enforced?",
        kit_checks: &["ZKS-ROOT-STALE-ACCEPTED", "ZKS-ROOT-HISTORY-UNBOUNDED"],
        manual_step: Some("Document the window and set root_history_limit in the configuration."),
    },
    ChecklistItem {
        id: "CL-10",
        class: VulnClass::RootHandling,
        question: "Who may add roots, and does the tree depth match the circuit?",
        kit_checks: &["ZKS-LINT-MISSING-AUTH"],
        manual_step: Some("Compare the contract's tree parameters with the circuit's."),
    },
    ChecklistItem {
        id: "CL-11",
        class: VulnClass::UnboundProof,
        question: "Are the recipient and the amount public inputs that the contract recomputes from its arguments?",
        kit_checks: &["ZKS-PROOF-UNBOUND-RECIPIENT", "ZKS-PROOF-UNBOUND-AMOUNT"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-12",
        class: VulnClass::UnboundProof,
        question: "Are the chain and the contract identifiers bound into the statement?",
        kit_checks: &[],
        manual_step: Some(
            "The kit reports this check as unsupported; review the circuit's public inputs for a chain or contract identifier.",
        ),
    },
    ChecklistItem {
        id: "CL-13",
        class: VulnClass::UnboundProof,
        question: "Is the boolean result of every verification checked, and is an invalid proof refused?",
        kit_checks: &[
            "ZKS-LINT-UNCHECKED-VERIFY",
            "ZKS-POOL-INVALID-PROOF-ACCEPTED",
        ],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-14",
        class: VulnClass::KeyMismatch,
        question: "Does the deployed verifying key have the same fingerprint as the circuit artifact?",
        kit_checks: &["ZKS-VK-MISMATCH"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-15",
        class: VulnClass::KeyMismatch,
        question: "Was the verifying key produced by a trusted setup whose provenance you can verify?",
        kit_checks: &[],
        manual_step: Some(
            "Out of scope for the kit: review the ceremony transcript or setup process.",
        ),
    },
    ChecklistItem {
        id: "CL-16",
        class: VulnClass::UnusedPublicInput,
        question: "Is every declared public input constrained and used?",
        kit_checks: &[
            "ZKS-VK-UNCONSTRAINED-INPUT",
            "ZKS-LINT-UNUSED-PUBLIC-INPUT",
            "ZKS-INPUT-MUTATION-ACCEPTED",
        ],
        manual_step: Some("Review the circuit for inputs that appear in no constraint."),
    },
    ChecklistItem {
        id: "CL-17",
        class: VulnClass::MalformedCurveData,
        question: "Are malformed proofs and curve points rejected with a typed error instead of acceptance or an untyped panic?",
        kit_checks: &[
            "ZKS-PROOF-MUTATION-ACCEPTED",
            "ZKS-VERIFIER-PANIC",
            "ZKS-LINT-PANIC-ON-INPUT",
        ],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-18",
        class: VulnClass::MalleableProof,
        question: "Is uniqueness enforced through the nullifier and never through the proof bytes or their hash?",
        kit_checks: &["ZKS-PROOF-MALLEABLE-REPLAY"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-19",
        class: VulnClass::ResourceExhaustion,
        question: "Does worst-case verification and withdrawal stay within the resource budget?",
        kit_checks: &["ZKS-BUDGET-EXCEEDED"],
        manual_step: Some("Measure the deployed Wasm: native test runs omit Wasm VM costs."),
    },
    ChecklistItem {
        id: "CL-20",
        class: VulnClass::PrivilegedKeyChange,
        question: "Do all functions that change the verifying key, the verifier, or the admin require the admin's authorisation?",
        kit_checks: &["ZKS-LINT-MISSING-AUTH"],
        manual_step: None,
    },
    ChecklistItem {
        id: "CL-21",
        class: VulnClass::PrivilegedKeyChange,
        question: "Are key changes and upgrades protected by a delay, a multisig, or another guardrail?",
        kit_checks: &[],
        manual_step: Some(
            "The kit does not model guardrails: review the governance of upgrade and key rotation paths.",
        ),
    },
    ChecklistItem {
        id: "CL-22",
        class: VulnClass::FalsePrivacyClaim,
        question: "Do the privacy claims survive linkability through amounts, timing, recipients and the size of the anonymity set?",
        kit_checks: &[],
        manual_step: Some(
            "The kit does not analyse privacy claims: review them against the actual anonymity set and metadata.",
        ),
    },
];

pub fn items_for(class: VulnClass) -> impl Iterator<Item = &'static ChecklistItem> {
    CHECKLIST.iter().filter(move |item| item.class == class)
}

pub fn to_markdown() -> String {
    let mut out = String::from("# Audit checklist\n\n");
    out.push_str("This checklist is keyed to the Soroban ZK Sentinel threat-model taxonomy. Each item cites a bug class and either the kit checks that cover it or a manual step. A clean kit run does not tick an item by itself, and the kit is not an audit.\n\n");
    for class in VulnClass::ALL {
        out.push_str(&format!("## {} (`{}`)\n\n", class.title(), class.slug()));
        out.push_str(&format!(
            "Requirements: {}\n\n",
            class.requirements().join(", ")
        ));
        for item in items_for(class) {
            out.push_str(&format!("- [ ] **{}** {}\n", item.id, item.question));
            if !item.kit_checks.is_empty() {
                let rules: Vec<String> = item.kit_checks.iter().map(|r| format!("`{r}`")).collect();
                out.push_str(&format!("  - Kit checks: {}\n", rules.join(", ")));
            }
            if let Some(step) = item.manual_step {
                out.push_str(&format!("  - Manual step: {step}\n"));
            }
        }
        out.push('\n');
    }
    out
}

pub fn findings() -> Vec<Finding> {
    CHECKLIST
        .iter()
        .map(|item| {
            let mut finding = Finding::new(
                format!("ZKS-CHECKLIST-{}", item.id),
                FindingClass::ManualChecklistItem,
                Severity::Info,
                Confidence::High,
                format!("{}: {}", item.id, item.question),
                item.manual_step
                    .unwrap_or("Confirm the kit checks listed for this item ran and produced no findings, then review any gaps by hand."),
            )
            .with_requirements(item.class.requirements())
            .with_vulnerability_class(item.class.slug());
            if !item.kit_checks.is_empty() {
                finding = finding.with_evidence(format!("Kit checks: {}", item.kit_checks.join(", ")));
            }
            finding
        })
        .collect()
}
