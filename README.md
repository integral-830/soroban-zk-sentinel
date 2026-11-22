# Soroban ZK Sentinel

> Test the proof. Verify the contract. Protect the state.

Pre-audit security testing for Stellar ZK contracts.

Open-source adversarial testing and security analysis toolkit for ZK verifier contracts and privacy applications on Stellar Soroban.

**Status: experimental / pre-alpha.** No release exists. The workspace is being bootstrapped and nothing in this repository is ready for use.

## Not an audit

This project is contract-side pre-audit tooling. It does not prove circuit soundness, trusted-setup integrity, proof-generation randomness, or cryptographic correctness, and it does not replace circuit analyzers, formal verification, or a professional audit. A clean run must never be read as a statement that a contract is secure, safe, audited, or bug-free.

## Planned scope

- A Rust library with pluggable proof-backend adapters (Groth16/BN254, Noir/UltraHonk, RISC Zero Groth16), subject to verification of upstream support.
- A CLI (`zk-sentinel`) with `init`, `check`, and `report`.
- Backend-aware proof and public-input mutation, nullifier and Merkle-root property tests, verifying-key and action-binding checks, resource-budget checks, and ZK-specific static rules.
- Markdown, JSON, and SARIF reports.
- A reproducible corpus of flawed verifier and pool contracts, and a human audit checklist.

None of the above is implemented yet.

## Development

The toolchain is pinned in `rust-toolchain.toml`.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## License

Not yet selected.
