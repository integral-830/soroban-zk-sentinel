#![no_std]

mod pool;
mod verifier;

pub use pool::{MAX_ROOTS, Pool, PoolClient, PoolError, amount_to_scalar, recipient_to_scalar};
pub use verifier::{
    FR_MODULUS_BE, MAX_PUBLIC_INPUTS, PROOF_LEN, VK_DOMAIN_TAG, Verifier, VerifierClient,
    VerifierError,
};
