use ark_bn254::{Bn254, Fr};
use ark_groth16::{Groth16, ProvingKey};
use ark_relations::gr1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_relations::lc;
use ark_snark::SNARK;
use ark_std::rand::{SeedableRng, rngs::StdRng};
use soroban_zk_sentinel_core::adapter::AdapterError;

use crate::encoding::{encode_fr, parse_fr_canonical};
use crate::proof::{ParsedProof, ParsedVk};

pub const INPUT_ROOT: usize = 0;
pub const INPUT_NULLIFIER: usize = 1;
pub const INPUT_RECIPIENT: usize = 2;
pub const INPUT_AMOUNT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitShape {
    Full,
    NoAmount,
    NoAction,
}

impl CircuitShape {
    pub fn public_input_count(self) -> usize {
        match self {
            CircuitShape::Full => 4,
            CircuitShape::NoAmount => 3,
            CircuitShape::NoAction => 2,
        }
    }

    fn has_recipient(self) -> bool {
        !matches!(self, CircuitShape::NoAction)
    }

    fn has_amount(self) -> bool {
        matches!(self, CircuitShape::Full)
    }
}

#[derive(Clone)]
struct ToyWithdraw {
    shape: CircuitShape,
    secret: Option<Fr>,
    recipient: Option<Fr>,
    amount: Option<Fr>,
}

fn missing<T>(value: Option<T>) -> Result<T, SynthesisError> {
    value.ok_or(SynthesisError::AssignmentMissing)
}

impl ConstraintSynthesizer<Fr> for ToyWithdraw {
    fn generate_constraints(self, cs: ConstraintSystemRef<Fr>) -> Result<(), SynthesisError> {
        let secret = self.secret;
        let root = cs.new_input_variable(|| missing(secret.map(|s| s * s * s)))?;
        let nullifier = cs.new_input_variable(|| missing(secret.map(|s| s * s)))?;
        let recipient = if self.shape.has_recipient() {
            Some(cs.new_input_variable(|| missing(self.recipient))?)
        } else {
            None
        };
        let amount = if self.shape.has_amount() {
            Some(cs.new_input_variable(|| missing(self.amount))?)
        } else {
            None
        };
        let s = cs.new_witness_variable(|| missing(secret))?;
        cs.enforce_r1cs_constraint(|| lc!() + s, || lc!() + s, || lc!() + nullifier)?;
        cs.enforce_r1cs_constraint(|| lc!() + nullifier, || lc!() + s, || lc!() + root)?;
        if let Some(recipient) = recipient {
            let recipient_sq =
                cs.new_witness_variable(|| missing(self.recipient.map(|r| r * r)))?;
            cs.enforce_r1cs_constraint(
                || lc!() + recipient,
                || lc!() + recipient,
                || lc!() + recipient_sq,
            )?;
        }
        if let Some(amount) = amount {
            let amount_sq = cs.new_witness_variable(|| missing(self.amount.map(|a| a * a)))?;
            cs.enforce_r1cs_constraint(|| lc!() + amount, || lc!() + amount, || lc!() + amount_sq)?;
        }
        Ok(())
    }
}

pub struct ToyProof {
    pub proof: Vec<u8>,
    pub public_inputs: Vec<[u8; 32]>,
}

pub struct ToyWithdrawSetup {
    proving_key: ProvingKey<Bn254>,
    pub vk_bytes: Vec<u8>,
    pub shape: CircuitShape,
}

impl ToyWithdrawSetup {
    pub fn new(seed: u64) -> Result<Self, AdapterError> {
        Self::with_shape(seed, CircuitShape::Full)
    }

    pub fn with_shape(seed: u64, shape: CircuitShape) -> Result<Self, AdapterError> {
        let mut rng = StdRng::seed_from_u64(seed);
        let blank = ToyWithdraw {
            shape,
            secret: None,
            recipient: None,
            amount: None,
        };
        let (proving_key, vk) = Groth16::<Bn254>::circuit_specific_setup(blank, &mut rng)
            .map_err(|e| AdapterError::Unsupported(format!("setup failed: {e}")))?;
        let parsed = ParsedVk {
            alpha: vk.alpha_g1,
            beta: vk.beta_g2,
            gamma: vk.gamma_g2,
            delta: vk.delta_g2,
            ic: vk.gamma_abc_g1,
        };
        Ok(ToyWithdrawSetup {
            proving_key,
            vk_bytes: parsed.to_bytes(),
            shape,
        })
    }

    pub fn prove(
        &self,
        secret: u64,
        recipient: [u8; 32],
        amount: [u8; 32],
        rng_seed: u64,
    ) -> Result<ToyProof, AdapterError> {
        let secret = Fr::from(secret);
        let recipient_fr = parse_fr_canonical(&recipient)?;
        let amount_fr = parse_fr_canonical(&amount)?;
        let mut rng = StdRng::seed_from_u64(rng_seed);
        let circuit = ToyWithdraw {
            shape: self.shape,
            secret: Some(secret),
            recipient: Some(recipient_fr),
            amount: Some(amount_fr),
        };
        let proof = Groth16::<Bn254>::prove(&self.proving_key, circuit, &mut rng)
            .map_err(|e| AdapterError::Unsupported(format!("proving failed: {e}")))?;
        let parsed = ParsedProof {
            a: proof.a,
            b: proof.b,
            c: proof.c,
        };
        let mut public_inputs = vec![
            encode_fr(&(secret * secret * secret)),
            encode_fr(&(secret * secret)),
        ];
        if self.shape.has_recipient() {
            public_inputs.push(recipient);
        }
        if self.shape.has_amount() {
            public_inputs.push(amount);
        }
        Ok(ToyProof {
            proof: parsed.to_bytes(),
            public_inputs,
        })
    }
}
