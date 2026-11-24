use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Bytes, Env};
use soroban_zk_sentinel_checks::budget::{
    CHECK_BUDGET_LIMITS, CHECK_BUDGET_MEASURE, CHECK_POOL_BUDGET_MEASURE, MEASUREMENT_CAVEAT,
    RULE_BUDGET_EXCEEDED,
};
use soroban_zk_sentinel_checks::{
    BudgetCase, Outcome, PoolAbi, PoolTarget, ProofFactory, ProvedNote, Recipient,
    SorobanContractTarget, SorobanPoolTarget, ValidFixture, VerifierTarget, run_pool_budget_check,
    run_verifier_budget_check,
};
use soroban_zk_sentinel_core::{
    Backend, BudgetConfig, CheckStatus, Error, FindingClass, Result, VulnClass,
};
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;
use soroban_zk_sentinel_reference::{
    FR_MODULUS_BE, Pool, Verifier, VerifierClient, recipient_to_scalar,
};

fn scalar(value: u64) -> [u8; 32] {
    let mut s = [0u8; 32];
    s[24..].copy_from_slice(&value.to_be_bytes());
    s
}

fn modulus_minus_one() -> [u8; 32] {
    let mut s = FR_MODULUS_BE;
    s[31] -= 1;
    s
}

fn case(setup: &ToyWithdrawSetup, name: &str, recipient: [u8; 32], amount: [u8; 32]) -> BudgetCase {
    let proved = setup.prove(7, recipient, amount, 2).unwrap();
    BudgetCase {
        name: name.to_owned(),
        fixture: ValidFixture {
            backend: Backend::Groth16Bn254,
            proof: proved.proof,
            public_inputs: proved.public_inputs.iter().map(|i| i.to_vec()).collect(),
            vk_fingerprint: None,
            protocol: "26".to_owned(),
            source: name.to_owned(),
        },
    }
}

fn setup_cases() -> (ToyWithdrawSetup, Vec<BudgetCase>) {
    let setup = ToyWithdrawSetup::new(1).unwrap();
    let cases = vec![
        case(&setup, "typical", scalar(12345), scalar(1000)),
        case(
            &setup,
            "max_scalars",
            modulus_minus_one(),
            modulus_minus_one(),
        ),
    ];
    (setup, cases)
}

fn verifier_target(setup: &ToyWithdrawSetup) -> SorobanContractTarget {
    let env = Env::default();
    let address = env.register(Verifier, (Bytes::from_slice(&env, &setup.vk_bytes),));
    SorobanContractTarget::new(env, address, "verify").unwrap()
}

fn status(out: &soroban_zk_sentinel_checks::CampaignOutput, id: &str) -> CheckStatus {
    out.checks.iter().find(|c| c.check_id == id).unwrap().status
}

fn cpu(out: &soroban_zk_sentinel_checks::CampaignOutput, case: &str) -> u64 {
    out.stats[&format!("budget_{case}_cpu_instructions")]
        .parse()
        .unwrap()
}

#[test]
fn verification_resources_are_measured_through_soroban_and_are_deterministic() {
    let (setup, cases) = setup_cases();
    let target = verifier_target(&setup);
    let out = run_verifier_budget_check(&target, &cases, &BudgetConfig::default()).unwrap();
    assert_eq!(status(&out, CHECK_BUDGET_MEASURE), CheckStatus::Executed);
    assert!(cpu(&out, "typical") > 1_000_000, "{}", cpu(&out, "typical"));
    assert!(cpu(&out, "max_scalars") > 1_000_000);
    assert!(
        out.stats["budget_typical_memory_bytes"]
            .parse::<u64>()
            .unwrap()
            > 0
    );
    assert_eq!(out.stats["budget_measurement_caveat"], MEASUREMENT_CAVEAT);
    let again =
        run_verifier_budget_check(&verifier_target(&setup), &cases, &BudgetConfig::default())
            .unwrap();
    assert_eq!(out.stats, again.stats);
}

#[test]
fn without_configured_limits_the_limit_check_is_skipped_with_a_reason() {
    let (setup, cases) = setup_cases();
    let out = run_verifier_budget_check(&verifier_target(&setup), &cases, &BudgetConfig::default())
        .unwrap();
    assert!(out.findings.is_empty());
    assert_eq!(status(&out, CHECK_BUDGET_LIMITS), CheckStatus::Skipped);
    let reason = out
        .checks
        .iter()
        .find(|c| c.check_id == CHECK_BUDGET_LIMITS)
        .unwrap()
        .reason
        .clone()
        .unwrap();
    assert!(reason.contains("no budget limits"));
}

#[test]
fn limits_are_enforced_exactly_at_the_boundary() {
    let (setup, cases) = setup_cases();
    let measured = cpu(
        &run_verifier_budget_check(&verifier_target(&setup), &cases, &BudgetConfig::default())
            .unwrap(),
        "typical",
    );
    let worst = cases
        .iter()
        .map(|c| {
            let o = run_verifier_budget_check(
                &verifier_target(&setup),
                std::slice::from_ref(c),
                &BudgetConfig::default(),
            )
            .unwrap();
            cpu(&o, &c.name)
        })
        .max()
        .unwrap();
    assert!(worst >= measured);
    let at = BudgetConfig {
        max_cpu_instructions: Some(worst),
        ..BudgetConfig::default()
    };
    let ok = run_verifier_budget_check(&verifier_target(&setup), &cases, &at).unwrap();
    assert!(ok.findings.is_empty());
    assert_eq!(status(&ok, CHECK_BUDGET_LIMITS), CheckStatus::Executed);
    let below = BudgetConfig {
        max_cpu_instructions: Some(worst - 1),
        ..BudgetConfig::default()
    };
    let over = run_verifier_budget_check(&verifier_target(&setup), &cases, &below).unwrap();
    assert!(!over.findings.is_empty());
    let finding = &over.findings[0];
    assert_eq!(finding.rule_id, RULE_BUDGET_EXCEEDED);
    assert_eq!(finding.class, FindingClass::ConfirmedRuntimeViolation);
    assert_eq!(
        finding.vulnerability_class.as_deref(),
        Some(VulnClass::ResourceExhaustion.slug())
    );
    assert!(
        finding
            .evidence
            .as_deref()
            .unwrap()
            .contains("cpu instructions")
    );
}

#[test]
fn memory_limits_are_enforced_independently() {
    let (setup, cases) = setup_cases();
    let limits = BudgetConfig {
        max_memory_bytes: Some(1),
        ..BudgetConfig::default()
    };
    let out = run_verifier_budget_check(&verifier_target(&setup), &cases, &limits).unwrap();
    assert!(
        out.findings
            .iter()
            .all(|f| f.evidence.as_deref().unwrap().contains("memory bytes"))
    );
    assert_eq!(out.findings.len(), cases.len());
}

struct Silent;

impl VerifierTarget for Silent {
    fn verify(&self, _: &[u8], _: &[Vec<u8>]) -> Outcome {
        Outcome::Accepted
    }
}

struct Rejecting;

impl VerifierTarget for Rejecting {
    fn verify(&self, _: &[u8], _: &[Vec<u8>]) -> Outcome {
        Outcome::RejectedFalse
    }
}

#[test]
fn targets_that_do_not_report_resources_are_unsupported_not_passing() {
    let (_, cases) = setup_cases();
    let limits = BudgetConfig {
        max_cpu_instructions: Some(1),
        ..BudgetConfig::default()
    };
    let out = run_verifier_budget_check(&Silent, &cases, &limits).unwrap();
    assert!(out.findings.is_empty());
    assert_eq!(status(&out, CHECK_BUDGET_MEASURE), CheckStatus::Unsupported);
    assert_eq!(status(&out, CHECK_BUDGET_LIMITS), CheckStatus::Unsupported);
}

#[test]
fn a_rejected_fixture_skips_the_budget_checks() {
    let (_, cases) = setup_cases();
    let out = run_verifier_budget_check(&Rejecting, &cases, &BudgetConfig::default()).unwrap();
    assert_eq!(status(&out, CHECK_BUDGET_MEASURE), CheckStatus::Skipped);
    assert_eq!(status(&out, CHECK_BUDGET_LIMITS), CheckStatus::Skipped);
}

struct ToyFactory(ToyWithdrawSetup);

impl ProofFactory for ToyFactory {
    fn prove(&self, note: u64, recipient: &Recipient, amount: i128) -> Result<ProvedNote> {
        let mut amount_scalar = [0u8; 32];
        amount_scalar[16..].copy_from_slice(&(amount as u128).to_be_bytes());
        let proved = self
            .0
            .prove(note, recipient.scalar, amount_scalar, 99)
            .map_err(|e| Error::InvalidFixture(e.to_string()))?;
        Ok(ProvedNote {
            proof: proved.proof,
            root: proved.public_inputs[0].to_vec(),
            nullifier: proved.public_inputs[1].to_vec(),
        })
    }
}

fn reference_pool(setup: &ToyWithdrawSetup) -> Box<dyn PoolTarget> {
    let env = Env::default();
    env.mock_all_auths();
    let verifier = env.register(Verifier, (Bytes::from_slice(&env, &setup.vk_bytes),));
    let fingerprint = VerifierClient::new(&env, &verifier).vk_fingerprint();
    let admin = Address::generate(&env);
    let pool = env.register(Pool, (admin.clone(), verifier, fingerprint));
    Box::new(
        SorobanPoolTarget::new(
            env,
            pool,
            admin,
            PoolAbi::default(),
            Box::new(|env, address| recipient_to_scalar(env, address).to_array()),
        )
        .unwrap(),
    )
}

#[test]
fn withdrawal_storage_and_cpu_use_are_measured_and_limits_apply() {
    let setup = ToyWithdrawSetup::new(1).unwrap();
    let factory = ToyFactory(ToyWithdrawSetup::new(1).unwrap());
    let make = || reference_pool(&setup);
    let out = run_pool_budget_check(&make, &factory, &BudgetConfig::default(), 1000).unwrap();
    assert_eq!(
        status(&out, CHECK_POOL_BUDGET_MEASURE),
        CheckStatus::Executed
    );
    let writes: u32 = out.stats["budget_withdraw_write_entries"].parse().unwrap();
    assert!(
        writes >= 2,
        "nullifier and balance entries expected, got {writes}"
    );
    assert!(
        out.stats["budget_withdraw_cpu_instructions"]
            .parse::<u64>()
            .unwrap()
            > 1_000_000
    );

    let tight = BudgetConfig {
        max_write_entries: Some(1),
        ..BudgetConfig::default()
    };
    let over = run_pool_budget_check(&make, &factory, &tight, 1000).unwrap();
    assert_eq!(over.findings.len(), 1);
    assert!(
        over.findings[0]
            .evidence
            .as_deref()
            .unwrap()
            .contains("write entries")
    );
}

#[test]
fn pool_targets_without_metering_are_unsupported() {
    struct Plain(Box<dyn PoolTarget>);
    impl PoolTarget for Plain {
        fn recipient(&self, i: u32) -> Recipient {
            self.0.recipient(i)
        }
        fn deposit_root(&self, r: &[u8]) -> Outcome {
            self.0.deposit_root(r)
        }
        fn withdraw(&self, w: &soroban_zk_sentinel_checks::Withdrawal) -> Outcome {
            self.0.withdraw(w)
        }
        fn is_spent(&self, n: &[u8]) -> Option<bool> {
            self.0.is_spent(n)
        }
        fn balance(&self, r: u32) -> Option<i128> {
            self.0.balance(r)
        }
    }
    let setup = ToyWithdrawSetup::new(1).unwrap();
    let factory = ToyFactory(ToyWithdrawSetup::new(1).unwrap());
    let make = || -> Box<dyn PoolTarget> { Box::new(Plain(reference_pool(&setup))) };
    let out = run_pool_budget_check(&make, &factory, &BudgetConfig::default(), 1000).unwrap();
    assert_eq!(
        status(&out, CHECK_POOL_BUDGET_MEASURE),
        CheckStatus::Unsupported
    );
}
