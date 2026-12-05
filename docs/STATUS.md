# Project status

Soroban ZK Sentinel is **experimental / pre-alpha**. No release exists. Requirement IDs refer to `docs/PROJECT_CONTEXT.md`.

## Summary

| Measure | Value |
|---|---|
| Must requirements fully done | 18 of 21 |
| Must requirements partly done | 3 (FR-03, FR-08, FR-16) |
| Should/Could requirements done | 3 of 11 (FR-07, FR-27, FR-31) |
| All 32 requirements | 21 done, 3 partial, 8 not started (about 70% counting a partial as half) |
| Backends with an adapter | 1 of 3 (Groth16/BN254) |
| Corpus cases | 20 synthetic, all detected, all fixed variants clean |
| Automated tests | 219 passing in 39 test binaries, 0 failing |
| Verified with | Rust 1.97.1 (Ubuntu package), soroban-sdk 29.0.1, arkworks 0.6.0 |

The corpus figure is self-authored: it measures regressions against known cases and says nothing about real-world recall. Contract tests do not prove circuit correctness.

## Requirement by requirement

M = must, S = should, C = could.

| ID | P | Status | What exists / what is missing |
|---|---|---|---|
| FR-01 | M | Done | `crates/lint` detects verifier entrypoints, calls, pairing checks and BN254 use; tested on three samples plus the real reference crate. |
| FR-02 | M | Done | `crates/core/src/config.rs`: TOML with file:line:column errors, bounded input. The declared public-input schema is parsed but only partly used by checks (ZKS-I07). |
| FR-03 | M | Partial | Adapter trait and planners done; only Groth16/BN254 implemented. UltraHonk and RISC Zero not started (ZKS-I01 to I06). |
| FR-04 | M | Done | Valid-proof baseline before any attack, for verifier and pool. |
| FR-05 | M | Done | Seeded, bounded proof mutations incl. invalid points, infinity, subgroup, flag bits, swaps; unsupported kinds reported. |
| FR-06 | M | Done | Public-input mutations: modulus boundaries, aliases, zero, max, wrong length, missing, extra, wrong order. |
| FR-07 | S | Done | (-A, -B, C) malleability replay check. |
| FR-08 | M | Partial | `fuzz_one` and a bounded seeded run loop exist and are tested; `init --fuzz` scaffolds a cargo-fuzz target that was only syntax-checked. It was never built or run for 60 seconds (needs nightly + cargo-fuzz; ZKS-I12). |
| FR-09 | S | Not started | ZKS-I13. |
| FR-10 | M | Done | Nullifier single use. |
| FR-11 | M | Done | State unchanged after failed withdrawal (invalid and zero proofs); forced payout failure when the target offers a hook. |
| FR-12 | M | Done | Non-canonical nullifier aliases; non-canonical public inputs. |
| FR-13 | M | Done | Unknown roots; stale-root window (violation when a limit is configured, heuristic otherwise). |
| FR-14 | S | Not started | ZKS-I14. |
| FR-15 | M | Done | Fingerprint comparison with both hashes reported; fingerprint is as reported by the contract. |
| FR-16 | M | Partial | Recipient and amount binding done. Chain and contract identifier binding is reported as unsupported (ZKS-I15). |
| FR-17 | S | Not started | Lint covers missing auth only (ZKS-I16). |
| FR-18 | S | Not started | Needs research first (ZKS-I17). |
| FR-19 | M | Done | CPU, memory, read/write entries and bytes for verification and withdrawal. Native runs omit Wasm VM costs (ZKS-I08, I09). |
| FR-20 | M | Done | Configured limits enforced with exact boundary semantics; no default limits are invented. |
| FR-21 | S | Not started | ZKS-I18. |
| FR-22 | M | Done | Four rules, each with failing and passing tests; known limits: macro bodies, syntactic heuristics (ZKS-I19, I20). |
| FR-23 | C | Not started | Standalone lint only; no Scout integration. |
| FR-24 | M | Done, one gap | Markdown, JSON and SARIF with severity, location, reproduction input and fix hint. SARIF validates against the official 2.1.0 schema; **upload to GitHub code scanning was never tested** (ZKS-I24). |
| FR-25 | M | Done | Every report states what ran, was skipped or unsupported, and that it is not an audit. |
| FR-26 | M | Done | 20 cases, each with exploit test, kit test and a clean fixed variant. |
| FR-27 | S | Done | Each case has bug class, root cause, impact and source (all synthetic). |
| FR-28 | M | Done | `docs/AUDIT_CHECKLIST.md`, generated from data and kept in sync by a test. |
| FR-29 | M | Done | `init`, `check`, `report`. Sample check finishes in seconds; install time was not measured. Runtime campaigns on a user's own contract need a Rust harness for now (ZKS-I10). |
| FR-30 | S | Not started | ZKS-I22, I25. |
| FR-31 | S | Done | Same seed and inputs give identical output (tested for reports, mutation plans, fuzzing). |
| FR-32 | S | Not started | ZKS-I26. |

## Known limitations and things never verified

- Contracts run **natively** in the Soroban test environment. No Wasm build was possible in the original development container (no rustup, no `wasm32v1-none`), so budget numbers exclude Wasm VM costs and no Wasm contract has been tested.
- `cargo audit` could not be installed in the original container and was **not run** (ZKS-I23).
- The Rust toolchain used was Ubuntu's packaged 1.97.1, not the rustup distribution; `rust-toolchain.toml` was never exercised.
- SARIF ingestion by GitHub, cargo-fuzz execution, and the ten-minute install-to-report claim were not measured.
- UltraHonk, RISC Zero, Scout, Komet and the circuit analyzers were not researched or integrated.
- Protocol 26 went live on mainnet on 2026-05-06; the outcome of the Protocol 28 vote scheduled for 2026-09-16 was not verified (ZKS-I35).
- The toy circuit and pool are not a real Merkle/Poseidon circuit. The setup is a test setup with known randomness, not a trusted setup.
- The SARIF schema stored as test data has unreviewed redistribution terms (ZKS-I33).
- No license has been selected.

## Development notes that matter

- The Soroban test environment writes `test_snapshots/` on `Env` drop; they are git-ignored.
- In native test mode a Rust panic and a host-function trap both look like `Context/InvalidAction`; the harness tells them apart from diagnostic events and panic messages.
- Findings and exit codes: confirmed runtime violations, static warnings and heuristic suspicions count towards `--fail-on`; manual checklist items and unsupported checks never do.
