# Soroban ZK Sentinel

> Test the proof. Verify the contract. Protect the state.

Pre-audit security testing for Stellar ZK contracts.

Open-source adversarial testing and security analysis toolkit for ZK verifier contracts and privacy applications on Stellar Soroban.

**Status: experimental / pre-alpha.** No release exists, no license has been chosen yet, and several requirements are only partly done. See [docs/STATUS.md](docs/STATUS.md) for exactly what works and what does not.

## Not an audit

This is contract-side pre-audit tooling. It does not prove circuit soundness, trusted-setup integrity, proof-generation randomness or cryptographic correctness, and it does not replace circuit analyzers, formal verification or a professional audit. A clean run must never be read as a statement that a contract is secure, safe, audited or bug-free. Every report lists what was checked, skipped and unsupported.

## What it does today

- **Verifier checks** (Groth16 over BN254): a valid-proof baseline, then seeded, bounded proof and public-input mutations with backend-aware encodings (invalid points, infinity, subgroup, flag bits, modulus boundaries, aliases, wrong lengths).
- **Pool checks:** nullifier single use and canonical aliases, unknown and stale roots, proof binding to recipient and amount, state changes after failed withdrawals, invalid proofs and non-positive amounts, malleability replay.
- **Keys and budgets:** deployed-versus-artifact verifying-key fingerprint, unconstrained public inputs, CPU, memory and storage measurements with configurable limits.
- **Static lint:** missing auth on key changes, unchecked verify result, panics on input, unused public inputs, plus verifier-call detection.
- **Reports:** Markdown, JSON and SARIF 2.1.0, deterministic for a given seed.
- **A corpus of 20 synthetic flawed verifier and pool contracts**, each with an exploit test, detection by the kit, and a clean fixed variant. The detection rate is self-authored, not real-world recall.
- **An audit checklist** keyed to a twelve-class taxonomy: [docs/AUDIT_CHECKLIST.md](docs/AUDIT_CHECKLIST.md).

## Quick start

```bash
cargo build -p soroban-zk-sentinel-cli
cargo run -p soroban-zk-sentinel-cli -- check --crate-path examples/sample-registry   # exits 1, finds the missing auth
cargo run -p soroban-zk-sentinel-cli -- check --corpus ZKS-C003                       # runtime case: non-canonical input accepted
cargo run -p soroban-zk-sentinel-cli -- report --checklist
cargo run -p soroban-zk-sentinel-checks --example verifier_campaign                   # the library against the reference verifier
```

`zk-sentinel init` writes a starter `zk-sentinel.toml`. Exit codes: 0 clean at the `--fail-on` level (default high), 1 findings at or above it, 2 usage or input error.

Runtime campaigns on your own contract currently need a small Rust harness; see [docs/HARNESS.md](docs/HARNESS.md). Contracts run natively in the Soroban test environment, not as Wasm.

## Documentation

| Document | Purpose |
|---|---|
| [docs/STATUS.md](docs/STATUS.md) | What is done, partial and pending, requirement by requirement; known limitations |
| [docs/ROADMAP.md](docs/ROADMAP.md) | What to do next and the milestones |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Crates, data flow, encodings, rule IDs |
| [docs/HARNESS.md](docs/HARNESS.md) | Running the checks on your own contract |
| [docs/RESEARCH_LEDGER.md](docs/RESEARCH_LEDGER.md) | Sources for every external fact, and the known unknowns |
| [docs/ISSUES_BACKLOG.md](docs/ISSUES_BACKLOG.md) | 149 small issues with explicit blockers for the remaining work |
| [docs/PR_REVIEW_GUIDE.md](docs/PR_REVIEW_GUIDE.md) | What a pull request must satisfy to be merged |
| [docs/PROJECT_CONTEXT.md](docs/PROJECT_CONTEXT.md) | Product, requirements (FR-01 to FR-32) and threat model |
| [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md), [AGENTS.md](AGENTS.md) | How to contribute, disclosure policy, rules for AI agents |

## Development

The toolchain is pinned in `rust-toolchain.toml`.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## License

Not yet selected.
