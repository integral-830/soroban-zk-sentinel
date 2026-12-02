use soroban_sdk::{Bytes, BytesN, Env, Vec, contract, contractimpl, contracttype};

#[contracttype]
enum DataKey {
    Commitment,
}

#[contract]
pub struct CommitVerifierVulnerable;

#[contractimpl]
impl CommitVerifierVulnerable {
    pub fn __constructor(env: Env, commitment: BytesN<32>) {
        env.storage()
            .instance()
            .set(&DataKey::Commitment, &commitment);
    }

    #[allow(unused_variables)]
    pub fn verify(env: Env, proof: Bytes, public_inputs: Vec<BytesN<32>>) -> bool {
        let expected: BytesN<32> = env.storage().instance().get(&DataKey::Commitment).unwrap();
        env.crypto().sha256(&proof).to_bytes() == expected
    }
}
