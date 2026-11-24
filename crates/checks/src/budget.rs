use soroban_zk_sentinel_core::{
    BudgetConfig, CheckRecord, Confidence, Finding, FindingClass, Result, Severity, VulnClass,
};

use crate::campaign::{CampaignOutput, ValidFixture, hex};
use crate::pool::{PoolFactory, PoolTarget, ProofFactory, Withdrawal};
use crate::target::{Resources, VerifierTarget};

pub const CHECK_BUDGET_MEASURE: &str = "verification-resource-measurement";
pub const CHECK_BUDGET_LIMITS: &str = "verification-budget-limits";
pub const CHECK_POOL_BUDGET_MEASURE: &str = "withdrawal-resource-measurement";
pub const RULE_BUDGET_EXCEEDED: &str = "ZKS-BUDGET-EXCEEDED";

pub const MEASUREMENT_CAVEAT: &str = "figures come from the Soroban test environment; contracts registered natively do not include Wasm VM instantiation or execution costs, so measure the deployed Wasm for authoritative numbers";

#[derive(Debug, Clone)]
pub struct BudgetCase {
    pub name: String,
    pub fixture: ValidFixture,
}

fn has_limits(limits: &BudgetConfig) -> bool {
    limits.max_cpu_instructions.is_some()
        || limits.max_memory_bytes.is_some()
        || limits.max_read_entries.is_some()
        || limits.max_write_entries.is_some()
}

fn exceedances(resources: &Resources, limits: &BudgetConfig) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(limit) = limits.max_cpu_instructions
        && resources.cpu_instructions > limit
    {
        out.push(format!(
            "cpu instructions {} exceed the limit {limit}",
            resources.cpu_instructions
        ));
    }
    if let Some(limit) = limits.max_memory_bytes
        && resources.memory_bytes > limit
    {
        out.push(format!(
            "memory bytes {} exceed the limit {limit}",
            resources.memory_bytes
        ));
    }
    if let Some(limit) = limits.max_read_entries
        && resources.read_entries > limit
    {
        out.push(format!(
            "read entries {} exceed the limit {limit}",
            resources.read_entries
        ));
    }
    if let Some(limit) = limits.max_write_entries
        && resources.write_entries > limit
    {
        out.push(format!(
            "write entries {} exceed the limit {limit}",
            resources.write_entries
        ));
    }
    out
}

fn record_stats(out: &mut CampaignOutput, prefix: &str, name: &str, r: &Resources) {
    let key = |metric: &str| format!("{prefix}_{name}_{metric}");
    out.stats
        .insert(key("cpu_instructions"), r.cpu_instructions.to_string());
    out.stats
        .insert(key("memory_bytes"), r.memory_bytes.to_string());
    out.stats
        .insert(key("read_entries"), r.read_entries.to_string());
    out.stats
        .insert(key("write_entries"), r.write_entries.to_string());
    out.stats
        .insert(key("read_bytes"), r.read_bytes.to_string());
    out.stats
        .insert(key("write_bytes"), r.write_bytes.to_string());
}

fn exceeded_finding(
    subject: &str,
    case: &str,
    problems: &[String],
    input_hex: Option<String>,
) -> Finding {
    let mut finding = Finding::new(
        RULE_BUDGET_EXCEEDED,
        FindingClass::ConfirmedRuntimeViolation,
        Severity::High,
        Confidence::Medium,
        format!("{subject} exceeds the configured resource budget ({case})"),
        "A worst-case input made the operation use more resources than the configured budget. Operations above the network limits cannot be executed, so an attacker or an unlucky user can make the contract unusable.",
    )
    .with_requirements(VulnClass::ResourceExhaustion.requirements())
    .with_vulnerability_class(VulnClass::ResourceExhaustion.slug())
    .with_evidence(format!("{}\n{MEASUREMENT_CAVEAT}", problems.join("\n")))
    .with_fix_hint("Reduce the number of public inputs, avoid per-call storage growth, or batch the verification work.");
    if let Some(input_hex) = input_hex {
        finding = finding.with_reproduction(soroban_zk_sentinel_core::Reproduction {
            seed: None,
            input_hex: Some(input_hex),
            command: None,
        });
    }
    finding
}

pub fn run_verifier_budget_check(
    target: &dyn VerifierTarget,
    cases: &[BudgetCase],
    limits: &BudgetConfig,
) -> Result<CampaignOutput> {
    let mut out = CampaignOutput::default();
    out.stats.insert(
        "budget_measurement_caveat".to_owned(),
        MEASUREMENT_CAVEAT.to_owned(),
    );
    let mut measured_any = false;
    let mut unreported = false;
    let mut baseline_failed: Vec<String> = Vec::new();

    for case in cases {
        let (outcome, resources) =
            target.verify_measured(&case.fixture.proof, &case.fixture.public_inputs);
        if !outcome.is_accepted() {
            baseline_failed.push(format!("{}: {}", case.name, outcome.describe()));
            continue;
        }
        let Some(resources) = resources else {
            unreported = true;
            continue;
        };
        measured_any = true;
        record_stats(&mut out, "budget", &case.name, &resources);
        let problems = exceedances(&resources, limits);
        if !problems.is_empty() {
            out.findings.push(exceeded_finding(
                "Proof verification",
                &case.name,
                &problems,
                Some(hex(&case.fixture.proof)),
            ));
        }
    }

    if !baseline_failed.is_empty() {
        out.checks.push(CheckRecord::skipped(
            CHECK_BUDGET_MEASURE,
            &["FR-19"],
            format!(
                "a valid fixture was not accepted ({})",
                baseline_failed.join("; ")
            ),
        )?);
        out.checks.push(CheckRecord::skipped(
            CHECK_BUDGET_LIMITS,
            &["FR-20"],
            "measurement could not be completed",
        )?);
        return Ok(out);
    }
    if unreported || !measured_any {
        out.checks.push(CheckRecord::unsupported(
            CHECK_BUDGET_MEASURE,
            &["FR-19"],
            "the target does not report resource usage",
        )?);
        out.checks.push(CheckRecord::unsupported(
            CHECK_BUDGET_LIMITS,
            &["FR-20"],
            "the target does not report resource usage",
        )?);
        return Ok(out);
    }
    out.checks
        .push(CheckRecord::executed(CHECK_BUDGET_MEASURE, &["FR-19"]));
    if has_limits(limits) {
        out.checks
            .push(CheckRecord::executed(CHECK_BUDGET_LIMITS, &["FR-20"]));
    } else {
        out.checks.push(CheckRecord::skipped(
            CHECK_BUDGET_LIMITS,
            &["FR-20"],
            "no budget limits are configured; measurements are reported as statistics only",
        )?);
    }
    Ok(out)
}

pub fn run_pool_budget_check(
    new_pool: PoolFactory<'_>,
    factory: &dyn ProofFactory,
    limits: &BudgetConfig,
    amount: i128,
) -> Result<CampaignOutput> {
    let mut out = CampaignOutput::default();
    let pool: Box<dyn PoolTarget> = new_pool();
    let recipient = pool.recipient(1);
    let proved = factory.prove(7, &recipient, amount)?;
    pool.deposit_root(&proved.root);
    let withdrawal = Withdrawal {
        proof: proved.proof.clone(),
        root: proved.root.clone(),
        nullifier: proved.nullifier.clone(),
        recipient: recipient.id,
        amount,
    };
    let (outcome, resources) = pool.withdraw_measured(&withdrawal);
    if !outcome.is_accepted() {
        out.checks.push(CheckRecord::skipped(
            CHECK_POOL_BUDGET_MEASURE,
            &["FR-19"],
            format!(
                "the valid withdrawal was not accepted ({})",
                outcome.describe()
            ),
        )?);
        return Ok(out);
    }
    let Some(resources) = resources else {
        out.checks.push(CheckRecord::unsupported(
            CHECK_POOL_BUDGET_MEASURE,
            &["FR-19"],
            "the target does not report resource usage",
        )?);
        return Ok(out);
    };
    out.checks.push(CheckRecord::executed(
        CHECK_POOL_BUDGET_MEASURE,
        &["FR-19", "FR-20"],
    ));
    record_stats(&mut out, "budget", "withdraw", &resources);
    out.stats.insert(
        "budget_measurement_caveat".to_owned(),
        MEASUREMENT_CAVEAT.to_owned(),
    );
    let problems = exceedances(&resources, limits);
    if !problems.is_empty() {
        out.findings
            .push(exceeded_finding("Withdrawal", "withdraw", &problems, None));
    }
    Ok(out)
}
