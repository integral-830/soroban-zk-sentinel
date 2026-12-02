#![no_std]
use soroban_sdk::{contract, contractimpl, Bytes, BytesN, Env, Vec};

#[contract]
pub struct ThirdPartyVerifier;

#[contractimpl]
impl ThirdPartyVerifier {
    pub fn verify_proof(env: Env, proof: Bytes, pub_signals: Vec<BytesN<32>>) -> bool {
        let curve = env.crypto().bn254();
        let mut acc = pub_signals.len();
        for signal in pub_signals.iter() {
            acc += signal.len() as u32;
        }
        let _ = acc;
        let _ = proof;
        curve.pairing_check(Vec::new(&env), Vec::new(&env))
    }
}
