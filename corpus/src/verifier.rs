use soroban_sdk::crypto::bn254::{Bn254Fr, Bn254G1Affine, Bn254G2Affine};
use soroban_sdk::{Bytes, BytesN, Env, Vec, contract, contractimpl, contracttype};
use soroban_zk_sentinel_reference::{FR_MODULUS_BE, PROOF_LEN, VK_DOMAIN_TAG, VerifierError};

pub mod flaw {
    pub const NONE: u32 = 0;
    pub const ACCEPT_ALL: u32 = 1;
    pub const NONCANONICAL_INPUTS: u32 = 3;
    pub const TRAILING_BYTES: u32 = 4;
    pub const EXTRA_INPUTS: u32 = 5;
    pub const PANIC_SHORT_PROOF: u32 = 6;
    pub const PANIC_MISSING_INPUT: u32 = 7;
}

const G1_LEN: u32 = 64;
const G2_LEN: u32 = 128;
const VK_FIXED_LEN: u32 = G1_LEN + 3 * G2_LEN;

#[contracttype]
enum DataKey {
    Vk,
    Flaw,
}

#[contract]
pub struct FlawedVerifier;

fn g1(bytes: &Bytes, offset: u32) -> Bn254G1Affine {
    let raw: BytesN<64> = bytes
        .slice(offset..offset + G1_LEN)
        .try_into()
        .expect("slice length is fixed");
    Bn254G1Affine::from_bytes(raw)
}

fn g2(bytes: &Bytes, offset: u32) -> Bn254G2Affine {
    let raw: BytesN<128> = bytes
        .slice(offset..offset + G2_LEN)
        .try_into()
        .expect("slice length is fixed");
    Bn254G2Affine::from_bytes(raw)
}

#[contractimpl]
impl FlawedVerifier {
    pub fn __constructor(env: Env, vk: Bytes, flaw: u32) {
        env.storage().instance().set(&DataKey::Vk, &vk);
        env.storage().instance().set(&DataKey::Flaw, &flaw);
    }

    pub fn vk_fingerprint(env: Env) -> BytesN<32> {
        let vk: Bytes = env.storage().instance().get(&DataKey::Vk).unwrap();
        let mut tagged = Bytes::from_slice(&env, VK_DOMAIN_TAG);
        tagged.append(&vk);
        env.crypto().sha256(&tagged).to_bytes()
    }

    pub fn verify(
        env: Env,
        proof: Bytes,
        public_inputs: Vec<BytesN<32>>,
    ) -> Result<bool, VerifierError> {
        let active: u32 = env.storage().instance().get(&DataKey::Flaw).unwrap();
        if active == flaw::ACCEPT_ALL {
            return Ok(true);
        }
        if active == flaw::PANIC_SHORT_PROOF {
            let _last = proof.get(PROOF_LEN - 1).unwrap();
        }
        let vk: Bytes = env.storage().instance().get(&DataKey::Vk).unwrap();
        let ic_count = (vk.len() - VK_FIXED_LEN) / G1_LEN;
        let expected_inputs = ic_count - 1;
        if active == flaw::PANIC_MISSING_INPUT {
            let _last = public_inputs.get(expected_inputs - 1).unwrap();
        }
        let length_ok = if active == flaw::TRAILING_BYTES {
            proof.len() >= PROOF_LEN
        } else {
            proof.len() == PROOF_LEN
        };
        if !length_ok {
            return Err(VerifierError::BadProofLength);
        }
        let count_ok = if active == flaw::EXTRA_INPUTS {
            public_inputs.len() >= expected_inputs
        } else {
            public_inputs.len() == expected_inputs
        };
        if !count_ok {
            return Err(VerifierError::BadInputCount);
        }
        if active != flaw::NONCANONICAL_INPUTS {
            for input in public_inputs.iter() {
                if input.to_array() >= FR_MODULUS_BE {
                    return Err(VerifierError::NonCanonicalInput);
                }
            }
        }

        let bn = env.crypto().bn254();
        let alpha = g1(&vk, 0);
        let beta = g2(&vk, G1_LEN);
        let gamma = g2(&vk, G1_LEN + G2_LEN);
        let delta = g2(&vk, G1_LEN + 2 * G2_LEN);
        let mut vk_x = g1(&vk, VK_FIXED_LEN);
        for (i, input) in public_inputs
            .iter()
            .take(expected_inputs as usize)
            .enumerate()
        {
            let ic = g1(&vk, VK_FIXED_LEN + G1_LEN * (i as u32 + 1));
            let term = bn.g1_mul(&ic, &Bn254Fr::from_bytes(input));
            vk_x = bn.g1_add(&vk_x, &term);
        }
        let a = g1(&proof, 0);
        let b = g2(&proof, G1_LEN);
        let c = g1(&proof, G1_LEN + G2_LEN);
        let g1_points = Vec::from_array(&env, [a, -alpha, -vk_x, -c]);
        let g2_points = Vec::from_array(&env, [b, beta, gamma, delta]);
        Ok(bn.pairing_check(g1_points, g2_points))
    }
}
