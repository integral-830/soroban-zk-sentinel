use std::collections::BTreeMap;
use std::sync::OnceLock;

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Bytes, BytesN, Env};
use soroban_zk_sentinel_checks::{
    CampaignConfig, CampaignOutput, Outcome, PoolAbi, PoolCheckConfig, PoolTarget, Recipient,
    SorobanContractTarget, SorobanPoolTarget, ValidFixture, Withdrawal, check_verifying_key,
    query_fingerprint, run_malleability_check, run_pool_checks, run_verifier_campaign,
};
use soroban_zk_sentinel_core::{Backend, CheckRecord, Error, Finding, Result};
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;
use soroban_zk_sentinel_groth16_bn254::encoding::encode_fr;
use soroban_zk_sentinel_groth16_bn254::prover::{CircuitShape, ToyWithdrawSetup};
use soroban_zk_sentinel_lint::analyze_source;
use soroban_zk_sentinel_reference::{MAX_ROOTS, recipient_to_scalar};

use crate::commit_verifier_fixed::CommitVerifierFixed;
use crate::commit_verifier_vulnerable::CommitVerifierVulnerable;
use crate::factory::ToyProofFactory;
use crate::payout::Payout;
use crate::pool::{FlawedPool, flaw as pool_flaw};
use crate::verifier::{FlawedVerifier, FlawedVerifierClient, flaw};

pub const RUN_SEED: u64 = 1;
pub const RUN_MAX_MUTATIONS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Vulnerable,
    Fixed,
}

#[derive(Debug, Default)]
pub struct CaseRun {
    pub findings: Vec<Finding>,
    pub checks: Vec<CheckRecord>,
    pub stats: BTreeMap<String, String>,
}

impl CaseRun {
    pub fn absorb(&mut self, output: CampaignOutput) {
        self.findings.extend(output.findings);
        self.checks.extend(output.checks);
        self.stats.extend(output.stats);
    }

    pub fn rule_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self.findings.iter().map(|f| f.rule_id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

pub struct Material {
    pub setup: ToyWithdrawSetup,
    pub other_setup: ToyWithdrawSetup,
    pub fixture: ValidFixture,
}

pub fn material() -> Result<&'static Material> {
    static CELL: OnceLock<std::result::Result<Material, String>> = OnceLock::new();
    let built = CELL.get_or_init(|| {
        let build = || -> std::result::Result<Material, String> {
            let setup = ToyWithdrawSetup::new(1).map_err(|e| e.to_string())?;
            let other_setup = ToyWithdrawSetup::new(2).map_err(|e| e.to_string())?;
            let proof = setup
                .prove(
                    7,
                    encode_fr(&ark_scalar(12345)),
                    encode_fr(&ark_scalar(1000)),
                    2,
                )
                .map_err(|e| e.to_string())?;
            let fixture = ValidFixture {
                backend: Backend::Groth16Bn254,
                proof: proof.proof,
                public_inputs: proof.public_inputs.iter().map(|i| i.to_vec()).collect(),
                vk_fingerprint: None,
                protocol: "26".to_owned(),
                source: "arkworks toy withdraw circuit, setup seed 1, proof seed 2".to_owned(),
            };
            Ok(Material {
                setup,
                other_setup,
                fixture,
            })
        };
        build()
    });
    built.as_ref().map_err(|e| Error::InvalidFixture(e.clone()))
}

fn ark_scalar(value: u64) -> soroban_zk_sentinel_groth16_bn254::encoding::Scalar {
    soroban_zk_sentinel_groth16_bn254::encoding::scalar_from_u64(value)
}

fn config() -> CampaignConfig {
    CampaignConfig {
        seed: RUN_SEED,
        max_mutations: RUN_MAX_MUTATIONS,
    }
}

fn verifier_case(variant: Variant, flaw_code: u32, wrong_vk: bool) -> Result<CaseRun> {
    let m = material()?;
    let env = Env::default();
    let vulnerable = variant == Variant::Vulnerable;
    let vk = if vulnerable && wrong_vk {
        &m.other_setup.vk_bytes
    } else {
        &m.setup.vk_bytes
    };
    let active = if vulnerable { flaw_code } else { flaw::NONE };
    let address = env.register(FlawedVerifier, (Bytes::from_slice(&env, vk), active));
    let deployed = query_fingerprint(&env, &address, "vk_fingerprint")?;
    let target = SorobanContractTarget::new(env, address, "verify")?;
    let mut run = CaseRun::default();
    run.absorb(run_verifier_campaign(
        &Groth16Bn254Adapter,
        &target,
        &m.fixture,
        config(),
    )?);
    run.absorb(check_verifying_key(
        &Groth16Bn254Adapter,
        &m.setup.vk_bytes,
        "vk.bin",
        deployed.as_deref(),
    )?);
    Ok(run)
}

fn commit_case(variant: Variant) -> Result<CaseRun> {
    let m = material()?;
    let env = Env::default();
    let proof = Bytes::from_slice(&env, &m.fixture.proof);
    let (address, source, name) = match variant {
        Variant::Vulnerable => {
            let commitment: BytesN<32> = env.crypto().sha256(&proof).to_bytes();
            (
                env.register(CommitVerifierVulnerable, (commitment,)),
                include_str!("commit_verifier_vulnerable.rs"),
                "corpus/src/commit_verifier_vulnerable.rs",
            )
        }
        Variant::Fixed => {
            let mut transcript = proof.clone();
            for input in &m.fixture.public_inputs {
                transcript.append(&Bytes::from_slice(&env, input));
            }
            let commitment: BytesN<32> = env.crypto().sha256(&transcript).to_bytes();
            (
                env.register(CommitVerifierFixed, (commitment,)),
                include_str!("commit_verifier_fixed.rs"),
                "corpus/src/commit_verifier_fixed.rs",
            )
        }
    };
    let target = SorobanContractTarget::new(env, address, "verify")?;
    let mut run = CaseRun::default();
    run.absorb(run_verifier_campaign(
        &Groth16Bn254Adapter,
        &target,
        &m.fixture,
        config(),
    )?);
    run.absorb(check_verifying_key(
        &Groth16Bn254Adapter,
        &m.setup.vk_bytes,
        "vk.bin",
        None,
    )?);
    let lint = analyze_source(name, source).map_err(|e| Error::InvalidTarget(e.to_string()))?;
    run.findings.extend(lint.findings);
    run.checks.push(CheckRecord::executed(
        soroban_zk_sentinel_lint::CHECK_UNUSED_PUBLIC_INPUT,
        &["FR-22"],
    ));
    Ok(run)
}

fn registry_case(variant: Variant) -> Result<CaseRun> {
    let (source, name) = match variant {
        Variant::Vulnerable => (
            include_str!("key_registry_vulnerable.rs"),
            "corpus/src/key_registry_vulnerable.rs",
        ),
        Variant::Fixed => (
            include_str!("key_registry_fixed.rs"),
            "corpus/src/key_registry_fixed.rs",
        ),
    };
    let lint = analyze_source(name, source).map_err(|e| Error::InvalidTarget(e.to_string()))?;
    let mut run = CaseRun::default();
    run.findings.extend(lint.findings);
    run.checks.push(CheckRecord::executed(
        soroban_zk_sentinel_lint::CHECK_MISSING_AUTH,
        &["FR-22"],
    ));
    Ok(run)
}

pub fn shape_setup(shape: CircuitShape) -> Result<&'static ToyWithdrawSetup> {
    if shape == CircuitShape::Full {
        return Ok(&material()?.setup);
    }
    static NO_AMOUNT: OnceLock<std::result::Result<ToyWithdrawSetup, String>> = OnceLock::new();
    static NO_ACTION: OnceLock<std::result::Result<ToyWithdrawSetup, String>> = OnceLock::new();
    let (cell, seed) = if shape == CircuitShape::NoAmount {
        (&NO_AMOUNT, 3)
    } else {
        (&NO_ACTION, 4)
    };
    cell.get_or_init(|| ToyWithdrawSetup::with_shape(seed, shape).map_err(|e| e.to_string()))
        .as_ref()
        .map_err(|e| Error::InvalidFixture(e.clone()))
}

pub struct Deployment {
    pub env: Env,
    pub pool: Address,
    pub admin: Address,
    pub payout: Address,
    pub verifier: Address,
}

pub fn deploy(pool_flaw_code: u32, shape: CircuitShape, verifier_flaw: u32) -> Result<Deployment> {
    let setup = shape_setup(shape)?;
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();
    let verifier = env.register(
        FlawedVerifier,
        (Bytes::from_slice(&env, &setup.vk_bytes), verifier_flaw),
    );
    let fingerprint = FlawedVerifierClient::new(&env, &verifier).vk_fingerprint();
    let payout = env.register(Payout, ());
    let admin = Address::generate(&env);
    let pool = env.register(
        FlawedPool,
        (
            admin.clone(),
            verifier.clone(),
            fingerprint,
            payout.clone(),
            pool_flaw_code,
            shape.public_input_count() as u32,
        ),
    );
    Ok(Deployment {
        env,
        pool,
        admin,
        payout,
        verifier,
    })
}

struct Unavailable;

impl PoolTarget for Unavailable {
    fn recipient(&self, index: u32) -> Recipient {
        Recipient {
            id: index,
            scalar: [0u8; 32],
        }
    }
    fn deposit_root(&self, _: &[u8]) -> Outcome {
        Outcome::HostError("deployment failed".to_owned())
    }
    fn withdraw(&self, _: &Withdrawal) -> Outcome {
        Outcome::HostError("deployment failed".to_owned())
    }
    fn is_spent(&self, _: &[u8]) -> Option<bool> {
        None
    }
    fn balance(&self, _: u32) -> Option<i128> {
        None
    }
}

fn pool_target(
    pool_flaw_code: u32,
    shape: CircuitShape,
    verifier_flaw: u32,
) -> Result<Box<dyn PoolTarget>> {
    let d = deploy(pool_flaw_code, shape, verifier_flaw)?;
    let target = SorobanPoolTarget::new(
        d.env,
        d.pool,
        d.admin,
        PoolAbi::default(),
        Box::new(|env, address| recipient_to_scalar(env, address).to_array()),
    )?
    .with_payout_hook(d.payout, "set_fail")?;
    Ok(Box::new(target))
}

fn pool_case(
    variant: Variant,
    pool_flaw_code: u32,
    shape: CircuitShape,
    verifier_flaw: u32,
) -> Result<CaseRun> {
    let (pool_flaw_code, shape, verifier_flaw) = match variant {
        Variant::Vulnerable => (pool_flaw_code, shape, verifier_flaw),
        Variant::Fixed => (pool_flaw::NONE, CircuitShape::Full, flaw::NONE),
    };
    pool_target(pool_flaw_code, shape, verifier_flaw)?;
    let make = move || -> Box<dyn PoolTarget> {
        pool_target(pool_flaw_code, shape, verifier_flaw).unwrap_or_else(|_| Box::new(Unavailable))
    };
    let setup = shape_setup(shape)?;
    let factory = ToyProofFactory::new(setup);
    let mut config = PoolCheckConfig::new(RUN_SEED);
    config.root_history_limit = Some(MAX_ROOTS);
    let mut run = CaseRun::default();
    run.absorb(run_pool_checks(
        &Groth16Bn254Adapter,
        &make,
        &factory,
        &config,
    )?);
    run.absorb(run_malleability_check(
        &Groth16Bn254Adapter,
        &make,
        &factory,
        RUN_SEED,
    )?);
    Ok(run)
}

pub fn run_case(id: &str, variant: Variant) -> Result<CaseRun> {
    use pool_flaw as pf;
    match id {
        "ZKS-C009" => pool_case(variant, pf::REUSE, CircuitShape::Full, flaw::NONE),
        "ZKS-C010" => pool_case(
            variant,
            pf::ALIAS,
            CircuitShape::Full,
            flaw::NONCANONICAL_INPUTS,
        ),
        "ZKS-C011" => pool_case(variant, pf::UNKNOWN_ROOT, CircuitShape::Full, flaw::NONE),
        "ZKS-C012" => pool_case(variant, pf::UNBOUNDED_ROOTS, CircuitShape::Full, flaw::NONE),
        "ZKS-C013" => pool_case(variant, pf::NONE, CircuitShape::NoAction, flaw::NONE),
        "ZKS-C014" => pool_case(variant, pf::NONE, CircuitShape::NoAmount, flaw::NONE),
        "ZKS-C015" => pool_case(
            variant,
            pf::BURN_BEFORE_VERIFY,
            CircuitShape::Full,
            flaw::NONE,
        ),
        "ZKS-C016" => pool_case(
            variant,
            pf::PAYOUT_SWALLOWED,
            CircuitShape::Full,
            flaw::NONE,
        ),
        "ZKS-C017" => pool_case(variant, pf::MALLEABLE, CircuitShape::Full, flaw::NONE),
        "ZKS-C018" => pool_case(variant, pf::IGNORE_VERIFIER, CircuitShape::Full, flaw::NONE),
        "ZKS-C020" => registry_case(variant),
        "ZKS-C019" => pool_case(variant, pf::NONPOSITIVE, CircuitShape::Full, flaw::NONE),
        "ZKS-C001" => verifier_case(variant, flaw::ACCEPT_ALL, false),
        "ZKS-C002" => commit_case(variant),
        "ZKS-C003" => verifier_case(variant, flaw::NONCANONICAL_INPUTS, false),
        "ZKS-C004" => verifier_case(variant, flaw::TRAILING_BYTES, false),
        "ZKS-C005" => verifier_case(variant, flaw::EXTRA_INPUTS, false),
        "ZKS-C006" => verifier_case(variant, flaw::PANIC_SHORT_PROOF, false),
        "ZKS-C007" => verifier_case(variant, flaw::PANIC_MISSING_INPUT, false),
        "ZKS-C008" => verifier_case(variant, flaw::NONE, true),
        other => Err(Error::InvalidTarget(format!("unknown corpus case {other}"))),
    }
}
