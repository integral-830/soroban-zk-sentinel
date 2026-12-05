pub const CONFIG_TEMPLATE: &str = r#"# Soroban ZK Sentinel configuration (pre-alpha).
# Reports from this tool are not an audit.

[target]
# Contract crate to analyse statically.
crate_path = "."

[verifier]
# Only "groth16-bn254" has an adapter today.
backend = "groth16-bn254"
# verifying_key = "artifacts/vk.bin"

# Declare the public inputs in circuit order and what each one is bound to.
[[public_inputs]]
name = "root"
binding = "root"

[[public_inputs]]
name = "nullifier"
binding = "nullifier"

[[public_inputs]]
name = "recipient"
binding = "recipient"

[[public_inputs]]
name = "amount"
binding = "amount"

[run]
seed = 1
max_mutations = 256
"#;

pub const FUZZ_CARGO_TEMPLATE: &str = r#"[package]
name = "zk-sentinel-fuzz"
version = "0.0.0"
publish = false
edition = "2024"

[package.metadata]
cargo-fuzz = true

[dependencies]
libfuzzer-sys = "0.4"
soroban-sdk = { version = "=29.0.1", features = ["testutils"] }
soroban-zk-sentinel-checks = { path = "REPLACE_WITH_PATH_TO/crates/checks" }
soroban-zk-sentinel-core = { path = "REPLACE_WITH_PATH_TO/crates/core" }

[[bin]]
name = "verify_proof"
path = "fuzz_targets/verify_proof.rs"
test = false
doc = false
"#;

pub const FUZZ_TARGET_TEMPLATE: &str = r#"#![no_main]

use libfuzzer_sys::fuzz_target;
use soroban_zk_sentinel_checks::{ValidFixture, VerifierTarget, fuzz_one};
use soroban_zk_sentinel_core::Backend;

// EDIT: build the target and the valid fixture for your verifier contract.
fn target() -> impl VerifierTarget {
    unimplemented_target()
}

fn unimplemented_target() -> NoTarget {
    NoTarget
}

struct NoTarget;

impl VerifierTarget for NoTarget {
    fn verify(&self, _proof: &[u8], _public_inputs: &[Vec<u8>]) -> soroban_zk_sentinel_checks::Outcome {
        soroban_zk_sentinel_checks::Outcome::HostError("target not configured".to_owned())
    }
}

fn fixture() -> ValidFixture {
    ValidFixture {
        backend: Backend::Groth16Bn254,
        proof: Vec::new(),
        public_inputs: Vec::new(),
        vk_fingerprint: None,
        protocol: "26".to_owned(),
        source: "EDIT: describe where the valid proof came from".to_owned(),
    }
}

fuzz_target!(|data: &[u8]| {
    let _ = fuzz_one(&target(), &fixture(), data);
});
"#;
