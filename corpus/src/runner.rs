use std::collections::BTreeMap;
use std::sync::OnceLock;

use soroban_sdk::{Bytes, BytesN, Env};
use soroban_zk_sentinel_checks::{
    CampaignConfig, CampaignOutput, SorobanContractTarget, ValidFixture, check_verifying_key,
    query_fingerprint, run_verifier_campaign,
};
use soroban_zk_sentinel_core::{Backend, CheckRecord, Error, Finding, Result};
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;
use soroban_zk_sentinel_groth16_bn254::encoding::encode_fr;
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;
use soroban_zk_sentinel_lint::analyze_source;

use crate::commit_verifier_fixed::CommitVerifierFixed;
use crate::commit_verifier_vulnerable::CommitVerifierVulnerable;
use crate::verifier::{FlawedVerifier, flaw};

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

pub fn run_case(id: &str, variant: Variant) -> Result<CaseRun> {
    match id {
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
