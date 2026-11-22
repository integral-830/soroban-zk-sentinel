use ark_bn254::Fr;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Bytes, BytesN, Env, Vec};
use soroban_zk_sentinel_groth16_bn254::encoding::encode_fr;
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;
use soroban_zk_sentinel_reference::{
    Pool, PoolClient, PoolError, Verifier, VerifierClient, amount_to_scalar, recipient_to_scalar,
};

struct World {
    env: Env,
    admin: Address,
    pool: Address,
    verifier: Address,
    setup: ToyWithdrawSetup,
}

fn world() -> World {
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();
    let setup = ToyWithdrawSetup::new(1).unwrap();
    let verifier = env.register(Verifier, (Bytes::from_slice(&env, &setup.vk_bytes),));
    let fingerprint = VerifierClient::new(&env, &verifier).vk_fingerprint();
    let admin = Address::generate(&env);
    let pool = env.register(Pool, (admin.clone(), verifier.clone(), fingerprint));
    World {
        env,
        admin,
        pool,
        verifier,
        setup,
    }
}

fn bytes32(env: &Env, raw: &[u8; 32]) -> BytesN<32> {
    BytesN::from_array(env, raw)
}

struct Withdrawal {
    proof: Bytes,
    root: BytesN<32>,
    nullifier: BytesN<32>,
    recipient: Address,
    amount: i128,
    inputs: Vec<BytesN<32>>,
}

fn withdrawal(w: &World, secret: u64, amount: i128) -> Withdrawal {
    let recipient = Address::generate(&w.env);
    let recipient_scalar = recipient_to_scalar(&w.env, &recipient).to_array();
    let amount_scalar = amount_to_scalar(&w.env, amount).to_array();
    let proved = w
        .setup
        .prove(secret, recipient_scalar, amount_scalar, 99)
        .unwrap();
    let inputs: Vec<BytesN<32>> = Vec::from_iter(
        &w.env,
        proved.public_inputs.iter().map(|i| bytes32(&w.env, i)),
    );
    Withdrawal {
        proof: Bytes::from_slice(&w.env, &proved.proof),
        root: bytes32(&w.env, &proved.public_inputs[0]),
        nullifier: bytes32(&w.env, &proved.public_inputs[1]),
        recipient,
        amount,
        inputs,
    }
}

#[test]
fn recipient_scalar_is_always_below_the_scalar_modulus() {
    let env = Env::default();
    for _ in 0..50 {
        let scalar = recipient_to_scalar(&env, &Address::generate(&env)).to_array();
        assert!(scalar < soroban_zk_sentinel_reference::FR_MODULUS_BE);
    }
}

#[test]
fn verifier_accepts_the_valid_proof_through_the_soroban_environment() {
    let w = world();
    let wd = withdrawal(&w, 7, 1000);
    let client = VerifierClient::new(&w.env, &w.verifier);
    assert_eq!(client.try_verify(&wd.proof, &wd.inputs), Ok(Ok(true)));
    assert_eq!(client.input_count(), 4);
}

#[test]
fn verifier_rejects_a_changed_public_input() {
    let w = world();
    let wd = withdrawal(&w, 7, 1000);
    let client = VerifierClient::new(&w.env, &w.verifier);
    let mut changed = wd.inputs.clone();
    changed.set(3, bytes32(&w.env, &encode_fr(&Fr::from(1001u64))));
    assert_eq!(client.try_verify(&wd.proof, &changed), Ok(Ok(false)));
}

#[test]
fn verifier_returns_controlled_errors_for_bad_lengths_and_non_canonical_inputs() {
    let w = world();
    let wd = withdrawal(&w, 7, 1000);
    let client = VerifierClient::new(&w.env, &w.verifier);
    let short = Bytes::from_slice(&w.env, &[0u8; 255]);
    assert!(client.try_verify(&short, &wd.inputs).is_err());
    let mut fewer = wd.inputs.clone();
    fewer.pop_back();
    assert!(client.try_verify(&wd.proof, &fewer).is_err());
    let mut alias = wd.inputs.clone();
    alias.set(0, bytes32(&w.env, &[0xff; 32]));
    assert!(client.try_verify(&wd.proof, &alias).is_err());
}

#[test]
fn pool_accepts_a_valid_withdrawal_once() {
    let w = world();
    let wd = withdrawal(&w, 7, 1000);
    let pool = PoolClient::new(&w.env, &w.pool);
    pool.deposit(&w.admin, &wd.root);
    pool.withdraw(
        &wd.proof,
        &wd.root,
        &wd.nullifier,
        &wd.recipient,
        &wd.amount,
    );
    assert_eq!(pool.balance(&wd.recipient), 1000);
    assert!(pool.is_spent(&wd.nullifier));
    let second = pool.try_withdraw(
        &wd.proof,
        &wd.root,
        &wd.nullifier,
        &wd.recipient,
        &wd.amount,
    );
    assert_eq!(second, Err(Ok(PoolError::NullifierSpent)));
    assert_eq!(pool.balance(&wd.recipient), 1000);
}

#[test]
fn pool_rejects_unknown_roots_and_redirected_recipients() {
    let w = world();
    let wd = withdrawal(&w, 7, 1000);
    let pool = PoolClient::new(&w.env, &w.pool);
    let unknown = pool.try_withdraw(
        &wd.proof,
        &wd.root,
        &wd.nullifier,
        &wd.recipient,
        &wd.amount,
    );
    assert_eq!(unknown, Err(Ok(PoolError::UnknownRoot)));
    pool.deposit(&w.admin, &wd.root);
    let thief = Address::generate(&w.env);
    let redirected = pool.try_withdraw(&wd.proof, &wd.root, &wd.nullifier, &thief, &wd.amount);
    assert_eq!(redirected, Err(Ok(PoolError::InvalidProof)));
    let inflated = pool.try_withdraw(
        &wd.proof,
        &wd.root,
        &wd.nullifier,
        &wd.recipient,
        &(wd.amount + 1),
    );
    assert_eq!(inflated, Err(Ok(PoolError::InvalidProof)));
    assert!(!pool.is_spent(&wd.nullifier));
}

#[test]
fn pool_root_history_is_bounded() {
    let w = world();
    let pool = PoolClient::new(&w.env, &w.pool);
    let first = withdrawal(&w, 3, 10);
    pool.deposit(&w.admin, &first.root);
    for secret in 4..(4 + soroban_zk_sentinel_reference::MAX_ROOTS as u64) {
        let next = withdrawal(&w, secret, 10);
        pool.deposit(&w.admin, &next.root);
    }
    let stale = pool.try_withdraw(
        &first.proof,
        &first.root,
        &first.nullifier,
        &first.recipient,
        &first.amount,
    );
    assert_eq!(stale, Err(Ok(PoolError::UnknownRoot)));
}

#[test]
fn pool_rejects_non_canonical_nullifier_aliases() {
    let w = world();
    let wd = withdrawal(&w, 7, 1000);
    let pool = PoolClient::new(&w.env, &w.pool);
    pool.deposit(&w.admin, &wd.root);
    let mut alias = wd.nullifier.to_array();
    let modulus = soroban_zk_sentinel_reference::FR_MODULUS_BE;
    let mut carry = 0u16;
    for i in (0..32).rev() {
        let sum = alias[i] as u16 + modulus[i] as u16 + carry;
        alias[i] = (sum & 0xff) as u8;
        carry = sum >> 8;
    }
    let result = pool.try_withdraw(
        &wd.proof,
        &wd.root,
        &bytes32(&w.env, &alias),
        &wd.recipient,
        &wd.amount,
    );
    assert_eq!(result, Err(Ok(PoolError::NonCanonicalNullifier)));
}

#[test]
fn pool_rejects_a_verifier_with_an_unexpected_key() {
    let w = world();
    let other = ToyWithdrawSetup::new(2).unwrap();
    let other_verifier = w
        .env
        .register(Verifier, (Bytes::from_slice(&w.env, &other.vk_bytes),));
    let fingerprint = VerifierClient::new(&w.env, &w.verifier).vk_fingerprint();
    let pool_address = w
        .env
        .register(Pool, (w.admin.clone(), other_verifier, fingerprint));
    let pool = PoolClient::new(&w.env, &pool_address);
    let wd = withdrawal(&w, 7, 1000);
    pool.deposit(&w.admin, &wd.root);
    let result = pool.try_withdraw(
        &wd.proof,
        &wd.root,
        &wd.nullifier,
        &wd.recipient,
        &wd.amount,
    );
    assert_eq!(result, Err(Ok(PoolError::VerifyingKeyMismatch)));
}

#[test]
fn only_the_admin_may_deposit_roots() {
    let w = world();
    let pool = PoolClient::new(&w.env, &w.pool);
    let intruder = Address::generate(&w.env);
    let result = pool.try_deposit(&intruder, &bytes32(&w.env, &[1u8; 32]));
    assert_eq!(result, Err(Ok(PoolError::NotAdmin)));
}
