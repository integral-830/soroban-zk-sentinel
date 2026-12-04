use soroban_zk_sentinel_checks::{ProofFactory, ProvedNote, Recipient};
use soroban_zk_sentinel_core::{Error, Result};
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;

pub struct ToyProofFactory<'a> {
    setup: &'a ToyWithdrawSetup,
}

impl<'a> ToyProofFactory<'a> {
    pub fn new(setup: &'a ToyWithdrawSetup) -> Self {
        ToyProofFactory { setup }
    }
}

pub fn amount_scalar(amount: i128) -> [u8; 32] {
    let mut scalar = [0u8; 32];
    scalar[16..].copy_from_slice(&(amount as u128).to_be_bytes());
    scalar
}

impl ProofFactory for ToyProofFactory<'_> {
    fn prove(&self, note: u64, recipient: &Recipient, amount: i128) -> Result<ProvedNote> {
        let proved = self
            .setup
            .prove(note, recipient.scalar, amount_scalar(amount), 99)
            .map_err(|e| Error::InvalidFixture(e.to_string()))?;
        Ok(ProvedNote {
            proof: proved.proof,
            root: proved.public_inputs[0].to_vec(),
            nullifier: proved.public_inputs[1].to_vec(),
        })
    }
}
