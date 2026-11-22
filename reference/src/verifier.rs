use soroban_sdk::crypto::bn254::{Bn254Fr, Bn254G1Affine, Bn254G2Affine};
use soroban_sdk::{Bytes, BytesN, Env, Vec, contract, contracterror, contractimpl, contracttype};

pub const PROOF_LEN: u32 = 256;
pub const G1_LEN: u32 = 64;
pub const G2_LEN: u32 = 128;
pub const VK_FIXED_LEN: u32 = G1_LEN + 3 * G2_LEN;
pub const MAX_PUBLIC_INPUTS: u32 = 64;
pub const VK_DOMAIN_TAG: &[u8] = b"zk-sentinel/groth16-bn254/vk/v1";

pub const FR_MODULUS_BE: [u8; 32] = [
    0x30, 0x64, 0x4e, 0x72, 0xe1, 0x31, 0xa0, 0x29, 0xb8, 0x50, 0x45, 0xb6, 0x81, 0x81, 0x58, 0x5d,
    0x28, 0x33, 0xe8, 0x48, 0x79, 0xb9, 0x70, 0x91, 0x43, 0xe1, 0xf5, 0x93, 0xf0, 0x00, 0x00, 0x01,
];

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VerifierError {
    BadVerifyingKey = 1,
    BadProofLength = 2,
    BadInputCount = 3,
    NonCanonicalInput = 4,
}

#[contracttype]
enum DataKey {
    Vk,
}

#[contract]
pub struct Verifier;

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
impl Verifier {
    pub fn __constructor(env: Env, vk: Bytes) -> Result<(), VerifierError> {
        let len = vk.len();
        if len < VK_FIXED_LEN + G1_LEN
            || !(len - VK_FIXED_LEN).is_multiple_of(G1_LEN)
            || (len - VK_FIXED_LEN) / G1_LEN > MAX_PUBLIC_INPUTS + 1
        {
            return Err(VerifierError::BadVerifyingKey);
        }
        env.storage().instance().set(&DataKey::Vk, &vk);
        Ok(())
    }

    pub fn vk_fingerprint(env: Env) -> BytesN<32> {
        let vk: Bytes = env.storage().instance().get(&DataKey::Vk).unwrap();
        let mut tagged = Bytes::from_slice(&env, VK_DOMAIN_TAG);
        tagged.append(&vk);
        env.crypto().sha256(&tagged).to_bytes()
    }

    pub fn input_count(env: Env) -> u32 {
        let vk: Bytes = env.storage().instance().get(&DataKey::Vk).unwrap();
        (vk.len() - VK_FIXED_LEN) / G1_LEN - 1
    }

    pub fn verify(
        env: Env,
        proof: Bytes,
        public_inputs: Vec<BytesN<32>>,
    ) -> Result<bool, VerifierError> {
        if proof.len() != PROOF_LEN {
            return Err(VerifierError::BadProofLength);
        }
        let vk: Bytes = env.storage().instance().get(&DataKey::Vk).unwrap();
        let ic_count = (vk.len() - VK_FIXED_LEN) / G1_LEN;
        if public_inputs.len() != ic_count - 1 {
            return Err(VerifierError::BadInputCount);
        }
        for input in public_inputs.iter() {
            if input.to_array() >= FR_MODULUS_BE {
                return Err(VerifierError::NonCanonicalInput);
            }
        }

        let bn = env.crypto().bn254();
        let alpha = g1(&vk, 0);
        let beta = g2(&vk, G1_LEN);
        let gamma = g2(&vk, G1_LEN + G2_LEN);
        let delta = g2(&vk, G1_LEN + 2 * G2_LEN);

        let mut vk_x = g1(&vk, VK_FIXED_LEN);
        for (i, input) in public_inputs.iter().enumerate() {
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
