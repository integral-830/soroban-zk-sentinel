# Research ledger

Every external fact the code relies on, with where it came from. Access date for entries marked 2026-11-22 is that day. Confidence: High = read from tagged source or confirmed by a passing test; Medium = from official prose, not cross-checked; Low = not confirmed.

| # | Claim | Source | Version / commit | Accessed | Confidence |
|---|---|---|---|---|---|
| 1 | CAP-74 (Protocol 25) adds BN254 `g1_add`, `g1_mul`, `pairing_check`; CAP-75 adds Poseidon permutations; CAP-80 (Protocol 26) adds `g1_msm`, `g1_is_on_curve`, and `fr_*` arithmetic | https://developers.stellar.org/docs/build/apps/zk | page as of access | 2026-11-22 | Medium |
| 2 | Protocol 26 went live on mainnet on 2026-05-06 | stellar.org Yardstick upgrade guide; stellar-validators mailing list | n/a | 2026-11-22 | High |
| 3 | A Protocol 28 mainnet vote was scheduled for 2026-09-16; **the outcome is not verified** | stellar-dev mailing list | n/a | 2026-11-22 | Low |
| 4 | BN254 byte encodings: G1 `be(X)\|\|be(Y)`, G2 `be(c1)\|\|be(c0)`, infinity all zeros, flag bits clear, G2 subgroup check | `src/crypto/bn254.rs` in crate soroban-sdk | 29.0.1 | 2026-11-22 | High (also confirmed: a proof built with arkworks verifies in the Soroban host) |
| 5 | The host reduces a scalar at or above the modulus, so `x` and `x + r` verify identically in the toy verifier | corpus case ZKS-C003 exploit test | soroban-env-host 29.0.1 | 2026-11-22 | High (test) |
| 6 | `env.cost_estimate().resources()` reports instructions, memory, entries and bytes of the last invocation; native contracts omit Wasm VM costs | `testutils/cost_estimate.rs` (soroban-sdk), `InvocationResources` (soroban-env-host) | 29.0.1 | 2026-11-22 | High |
| 7 | In native test mode a Rust panic and a host-function trap both surface as `Error(Context, InvalidAction)`; diagnostic events carry `caught panic '<message>'`; host BN254 errors arrive as panic messages starting with `Bn254` | Probe tests in this repository | soroban-sdk 29.0.1 | 2026-11-22 | High (tests) |
| 8 | arkworks 0.6: `ark-relations` constraints live in `gr1cs`; Groth16 extends the QAP domain with one entry per instance variable, so generated keys never have an infinity IC point | `r1cs_to_qap.rs` (ark-groth16) | 0.6.0 | 2026-11-22 | High |
| 9 | SARIF 2.1.0 JSON schema (draft-04) used for validation | https://github.com/oasis-tcs/sarif-spec (`sarif-2.1/schema/sarif-schema-2.1.0.json`) | sha256 `c3b4bb2d6093897483348925aaa73af03b3e3f4bd4ca38cef26dcb4212a2682e` | 2026-11-22 | High for validity; redistribution terms unreviewed |
| 10 | soroban-sdk 29.0.1 was the latest stable release (30.0.0-rc.1 existed) | https://index.crates.io | n/a | 2026-11-22 | High |
| 11 | Deeply nested source overflows the default thread stack in `syn`-based analysis | Test in `crates/lint` | syn 2 | 2026-11-22 | High (test) |
| 12 | The verification toolchain was Ubuntu's packaged Rust 1.97.1, not the rustup distribution | `rustc --version` in the container | 1.97.1 | 2026-11-22 | High |

## Known unknowns (not researched)

- UltraHonk: proof, key and public-input layouts of rs-soroban-ultrahonk; Noir and bb versions; license (ZKS-I056 to ZKS-I061).
- RISC Zero Groth16: seal, journal, image ID and claim handling of NethermindEth/stellar-risc0-verifier; license (ZKS-I073 to ZKS-I076).
- Scout, Komet, Picus, circomspect integration (FR-23).
- GitHub code scanning acceptance of the generated SARIF (ZKS-I027).
- cargo-fuzz execution, cargo-audit results (ZKS-I108, ZKS-I015).
- Current mainnet protocol and any change to the ZK host functions since Protocol 26 (ZKS-I147).
