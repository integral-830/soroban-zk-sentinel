use ark_bn254::Fr;
use soroban_sdk::{Bytes, Env};
use soroban_zk_sentinel_checks::{
    CampaignConfig, SorobanContractTarget, ValidFixture, run_verifier_campaign,
};
use soroban_zk_sentinel_core::{Backend, Report, RunMetadata};
use soroban_zk_sentinel_groth16_bn254::Groth16Bn254Adapter;
use soroban_zk_sentinel_groth16_bn254::encoding::encode_fr;
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;
use soroban_zk_sentinel_reference::Verifier;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let setup = ToyWithdrawSetup::new(1)?;
    let proved = setup.prove(
        7,
        encode_fr(&Fr::from(12345u64)),
        encode_fr(&Fr::from(1000u64)),
        2,
    )?;
    let fixture = ValidFixture {
        backend: Backend::Groth16Bn254,
        proof: proved.proof,
        public_inputs: proved.public_inputs.iter().map(|i| i.to_vec()).collect(),
        vk_fingerprint: None,
        protocol: "26".to_owned(),
        source: "arkworks toy withdraw circuit".to_owned(),
    };

    let env = Env::default();
    let contract = env.register(Verifier, (Bytes::from_slice(&env, &setup.vk_bytes),));
    let target = SorobanContractTarget::new(env, contract, "verify")?;

    let config = CampaignConfig {
        seed: 1,
        max_mutations: 300,
    };
    let output = run_verifier_campaign(&Groth16Bn254Adapter, &target, &fixture, config)?;

    let mut metadata = RunMetadata::new();
    metadata.seed = Some(config.seed);
    metadata.backend = Some("groth16-bn254".to_owned());
    metadata.target = Some("reference verifier".to_owned());
    metadata.assumptions.extend(output.stats);
    let mut report = Report::new(metadata);
    for check in output.checks {
        report.add_check(check);
    }
    for finding in output.findings {
        report.add_finding(finding);
    }
    println!("{}", soroban_zk_sentinel_core::render::to_markdown(&report));
    Ok(())
}
