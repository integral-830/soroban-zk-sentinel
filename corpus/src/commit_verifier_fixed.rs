use soroban_sdk::{Bytes, BytesN, Env, Vec, contract, contractimpl, contracttype};

#[contracttype]
enum DataKey {
    Commitment,
}

#[contract]
pub struct CommitVerifierFixed;

#[contractimpl]
impl CommitVerifierFixed {
    pub fn __constructor(env: Env, commitment: BytesN<32>) {
        env.storage()
            .instance()
            .set(&DataKey::Commitment, &commitment);
    }

    pub fn verify(env: Env, proof: Bytes, public_inputs: Vec<BytesN<32>>) -> bool {
        let expected: BytesN<32> = env.storage().instance().get(&DataKey::Commitment).unwrap();
        let mut transcript = proof.clone();
        for input in public_inputs.iter() {
            transcript.append(&Bytes::from(input));
        }
        env.crypto().sha256(&transcript).to_bytes() == expected
    }
}
