# Running the checks against your own contract

Today runtime campaigns are a **Rust library workflow**: the CLI runs static checks on any crate and runtime checks on the bundled corpus; running the runtime checks on your own contract needs a small harness. A configuration-driven CLI mode is planned (ZKS-I053).

Contracts run **natively** in the Soroban test environment (`env.register(Contract, ..)`). They do not run as Wasm, so CPU and memory figures exclude Wasm VM costs. Building and testing Wasm is planned (ZKS-I045, ZKS-I046).

## 1. Static checks and key comparison (no harness)

```bash
zk-sentinel init
zk-sentinel check --crate-path path/to/your/contract --format md
zk-sentinel check --config zk-sentinel.toml --crate-path path/to/contract \
  --deployed-fingerprint <64 hex chars> --format sarif --output zk.sarif
```

Set `verifier.verifying_key` in the configuration to the key built from your circuit artifacts (raw bytes or hex). The fingerprint is the value your verifier contract reports (for example a `vk_fingerprint()` function returning `BytesN<32>`).

## 2. Verifier campaign

Your verifier must expose a function taking the proof as `Bytes` and the public inputs as a vector of `Bytes` or `BytesN<32>`, and returning `bool` or `Result<bool, _>`. A complete, compile-checked example is `crates/checks/examples/verifier_campaign.rs`:

```bash
cargo run -p soroban-zk-sentinel-checks --example verifier_campaign
```

To use it, replace the reference verifier registration with your contract and the fixture with your own valid proof, public inputs and metadata. The campaign establishes the baseline first, then runs seeded, bounded proof and public-input mutations. Use `check_verifying_key`, `run_verifier_budget_check` and `run_fuzz` from the same crate for key consistency, budgets and bounded fuzzing.

## 3. Pool checks

Implement `PoolTarget` (or use `SorobanPoolTarget` with `PoolAbi` function names) and `ProofFactory` (it must produce valid proofs for a note, recipient and amount). `SorobanPoolTarget` assumes the recipient scalar is supplied by a closure you give it and the amount is a big-endian u128 scalar; adapt both to your contract (ZKS-I037). Then call `run_pool_checks`, `run_malleability_check` and `run_pool_budget_check`. Provide a payout failure hook with `with_payout_hook` so the forced-payout atomicity check can run; otherwise it is reported as unsupported.

## 4. Fuzzing

`zk-sentinel init --fuzz` writes a cargo-fuzz scaffold that calls `fuzz_one`. The scaffold was only syntax-checked; building and running it needs a nightly toolchain and cargo-fuzz (ZKS-I108). `run_fuzz` is a seeded random mutation loop, not coverage-guided fuzzing.

## What a report will not tell you

It states what ran, was skipped and is unsupported. It does not prove circuit soundness, trusted-setup integrity, proof-generation randomness or cryptographic correctness, and it is not an audit.
