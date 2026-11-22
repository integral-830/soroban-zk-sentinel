use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{
    Address, Bytes, BytesN, Env, Vec, contract, contracterror, contractevent, contractimpl,
    contracttype,
};

use crate::verifier::{FR_MODULUS_BE, VerifierClient};

pub const MAX_ROOTS: u32 = 8;
const LEDGER_TTL_THRESHOLD: u32 = 100_000;
const LEDGER_TTL_EXTEND_TO: u32 = 500_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum PoolError {
    UnknownRoot = 1,
    NullifierSpent = 2,
    NonCanonicalNullifier = 3,
    InvalidProof = 4,
    InvalidAmount = 5,
    VerifyingKeyMismatch = 6,
    NotAdmin = 7,
}

#[contracttype]
enum DataKey {
    Admin,
    Verifier,
    ExpectedVkFingerprint,
    Roots,
    Nullifier(BytesN<32>),
    Balance(Address),
}

#[contractevent]
pub struct Withdrawn {
    #[topic]
    pub recipient: Address,
    pub amount: i128,
}

#[contract]
pub struct Pool;

pub fn recipient_to_scalar(env: &Env, recipient: &Address) -> BytesN<32> {
    let hash = env.crypto().sha256(&recipient.clone().to_xdr(env));
    let mut bytes = hash.to_array();
    bytes[0] &= 0x1f;
    BytesN::from_array(env, &bytes)
}

pub fn amount_to_scalar(env: &Env, amount: i128) -> BytesN<32> {
    let mut bytes = [0u8; 32];
    bytes[16..].copy_from_slice(&(amount as u128).to_be_bytes());
    BytesN::from_array(env, &bytes)
}

#[contractimpl]
impl Pool {
    pub fn __constructor(
        env: Env,
        admin: Address,
        verifier: Address,
        expected_vk_fingerprint: BytesN<32>,
    ) {
        let storage = env.storage().instance();
        storage.set(&DataKey::Admin, &admin);
        storage.set(&DataKey::Verifier, &verifier);
        storage.set(&DataKey::ExpectedVkFingerprint, &expected_vk_fingerprint);
        storage.set(&DataKey::Roots, &Vec::<BytesN<32>>::new(&env));
    }

    pub fn deposit(env: Env, admin: Address, root: BytesN<32>) -> Result<(), PoolError> {
        admin.require_auth();
        let stored: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if stored != admin {
            return Err(PoolError::NotAdmin);
        }
        let mut roots: Vec<BytesN<32>> = env.storage().instance().get(&DataKey::Roots).unwrap();
        roots.push_back(root);
        while roots.len() > MAX_ROOTS {
            roots.pop_front();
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
    ) -> Result<(), PoolError> {
        if amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        let roots: Vec<BytesN<32>> = env.storage().instance().get(&DataKey::Roots).unwrap();
        if !roots.contains(&root) {
            return Err(PoolError::UnknownRoot);
        }
        if nullifier.to_array() >= FR_MODULUS_BE {
            return Err(PoolError::NonCanonicalNullifier);
        }
        let nullifier_key = DataKey::Nullifier(nullifier.clone());
        if env.storage().persistent().has(&nullifier_key) {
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

        let inputs = Vec::from_array(
            &env,
            [
                root,
                nullifier,
                recipient_to_scalar(&env, &recipient),
                amount_to_scalar(&env, amount),
            ],
        );
        if !verifier.verify(&proof, &inputs) {
            return Err(PoolError::InvalidProof);
        }

        env.storage().persistent().set(&nullifier_key, &true);
        env.storage().persistent().extend_ttl(
            &nullifier_key,
            LEDGER_TTL_THRESHOLD,
            LEDGER_TTL_EXTEND_TO,
        );
        let balance_key = DataKey::Balance(recipient.clone());
        let current: i128 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        env.storage()
            .persistent()
            .set(&balance_key, &(current + amount));
        Withdrawn { recipient, amount }.publish(&env);
        Ok(())
    }
}
