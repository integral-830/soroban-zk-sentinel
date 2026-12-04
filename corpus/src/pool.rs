use soroban_sdk::{Address, Bytes, BytesN, Env, Vec, contract, contractimpl, contracttype};
use soroban_zk_sentinel_reference::{
    FR_MODULUS_BE, MAX_ROOTS, PoolError, VerifierClient, amount_to_scalar, recipient_to_scalar,
};

use crate::payout::PayoutClient;

pub mod flaw {
    pub const NONE: u32 = 0;
    pub const REUSE: u32 = 1;
    pub const ALIAS: u32 = 2;
    pub const UNKNOWN_ROOT: u32 = 3;
    pub const UNBOUNDED_ROOTS: u32 = 4;
    pub const BURN_BEFORE_VERIFY: u32 = 7;
    pub const PAYOUT_SWALLOWED: u32 = 8;
    pub const MALLEABLE: u32 = 9;
    pub const IGNORE_VERIFIER: u32 = 10;
    pub const NONPOSITIVE: u32 = 11;
}

#[contracttype]
enum DataKey {
    Admin,
    Verifier,
    ExpectedVkFingerprint,
    Payout,
    Flaw,
    InputCount,
    Roots,
    Nullifier(BytesN<32>),
    ProofHash(BytesN<32>),
    Balance(Address),
}

#[contract]
pub struct FlawedPool;

#[contractimpl]
impl FlawedPool {
    pub fn __constructor(
        env: Env,
        admin: Address,
        verifier: Address,
        expected_vk_fingerprint: BytesN<32>,
        payout: Address,
        flaw: u32,
        input_count: u32,
    ) {
        let storage = env.storage().instance();
        storage.set(&DataKey::Admin, &admin);
        storage.set(&DataKey::Verifier, &verifier);
        storage.set(&DataKey::ExpectedVkFingerprint, &expected_vk_fingerprint);
        storage.set(&DataKey::Payout, &payout);
        storage.set(&DataKey::Flaw, &flaw);
        storage.set(&DataKey::InputCount, &input_count);
        storage.set(&DataKey::Roots, &Vec::<BytesN<32>>::new(&env));
    }

    pub fn deposit(env: Env, admin: Address, root: BytesN<32>) -> Result<(), PoolError> {
        admin.require_auth();
        let stored: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if stored != admin {
            return Err(PoolError::NotAdmin);
        }
        let active: u32 = env.storage().instance().get(&DataKey::Flaw).unwrap();
        let mut roots: Vec<BytesN<32>> = env.storage().instance().get(&DataKey::Roots).unwrap();
        roots.push_back(root);
        if active != flaw::UNBOUNDED_ROOTS {
            while roots.len() > MAX_ROOTS {
                roots.pop_front();
            }
        }
        env.storage().instance().set(&DataKey::Roots, &roots);
        Ok(())
    }

    pub fn is_spent(env: Env, nullifier: BytesN<32>) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::Nullifier(nullifier))
    }

    pub fn balance(env: Env, who: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(who))
            .unwrap_or(0)
    }

    pub fn withdraw(
        env: Env,
        proof: Bytes,
        root: BytesN<32>,
        nullifier: BytesN<32>,
        recipient: Address,
        amount: i128,
    ) -> Result<bool, PoolError> {
        let active: u32 = env.storage().instance().get(&DataKey::Flaw).unwrap();
        if active != flaw::NONPOSITIVE && amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        let roots: Vec<BytesN<32>> = env.storage().instance().get(&DataKey::Roots).unwrap();
        if active != flaw::UNKNOWN_ROOT && !roots.contains(&root) {
            return Err(PoolError::UnknownRoot);
        }
        if active != flaw::ALIAS && nullifier.to_array() >= FR_MODULUS_BE {
            return Err(PoolError::NonCanonicalNullifier);
        }
        let nullifier_key = DataKey::Nullifier(nullifier.clone());
        let proof_hash: BytesN<32> = env.crypto().sha256(&proof).to_bytes();
        let proof_key = DataKey::ProofHash(proof_hash);
        let already_spent = if active == flaw::MALLEABLE {
            env.storage().persistent().has(&proof_key)
        } else {
            env.storage().persistent().has(&nullifier_key)
        };
        if active != flaw::REUSE && already_spent {
            return Err(PoolError::NullifierSpent);
        }

        let verifier_address: Address = env.storage().instance().get(&DataKey::Verifier).unwrap();
        let verifier = VerifierClient::new(&env, &verifier_address);
        let expected: BytesN<32> = env
            .storage()
            .instance()
            .get(&DataKey::ExpectedVkFingerprint)
            .unwrap();
        if verifier.vk_fingerprint() != expected {
            return Err(PoolError::VerifyingKeyMismatch);
        }

        if active == flaw::BURN_BEFORE_VERIFY {
            env.storage().persistent().set(&nullifier_key, &true);
        }

        let input_count: u32 = env.storage().instance().get(&DataKey::InputCount).unwrap();
        let mut inputs = Vec::<BytesN<32>>::new(&env);
        inputs.push_back(root);
        inputs.push_back(nullifier);
        if input_count >= 3 {
            inputs.push_back(recipient_to_scalar(&env, &recipient));
        }
        if input_count >= 4 {
            inputs.push_back(amount_to_scalar(&env, amount));
        }
        if active == flaw::IGNORE_VERIFIER {
            let _ = verifier.try_verify(&proof, &inputs);
        } else if !verifier.verify(&proof, &inputs) {
            return Ok(false);
        }

        let payout = PayoutClient::new(
            &env,
            &env.storage().instance().get(&DataKey::Payout).unwrap(),
        );
        if active == flaw::PAYOUT_SWALLOWED {
            env.storage().persistent().set(&nullifier_key, &true);
            if matches!(payout.try_pay(&recipient, &amount), Ok(Ok(()))) {
                credit(&env, &recipient, amount);
            }
            return Ok(true);
        }
        payout.pay(&recipient, &amount);

        env.storage().persistent().set(&nullifier_key, &true);
        env.storage().persistent().set(&proof_key, &true);
        credit(&env, &recipient, amount);
        Ok(true)
    }
}

fn credit(env: &Env, recipient: &Address, amount: i128) {
    let key = DataKey::Balance(recipient.clone());
    let current: i128 = env.storage().persistent().get(&key).unwrap_or(0);
    env.storage().persistent().set(&key, &(current + amount));
}
