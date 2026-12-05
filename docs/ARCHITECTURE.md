# Architecture

## Crates

| Crate | Path | Role |
|---|---|---|
| `soroban-zk-sentinel-core` | `crates/core` | Findings schema v1 and report, Markdown and SARIF renderers, TOML configuration, the `ProofAdapter` trait and mutation planners, seeded RNG, vulnerability taxonomy, audit checklist. No Soroban dependency. |
| `soroban-zk-sentinel-groth16-bn254` | `adapters/groth16-bn254` | Strict Groth16/BN254 encodings, proof and key parsing, native pairing oracle, semantic mutations, malleability transform, key fingerprint, optional `prover` feature (toy circuit shapes). |
| `soroban-zk-sentinel-checks` | `crates/checks` | Soroban runtime harness: targets, verifier campaign, pool checks, key consistency, budgets, fuzzing. |
| `soroban-zk-sentinel-lint` | `crates/lint` | `syn`-based static rules and verifier-call detection. |
| `soroban-zk-sentinel-cli` | `crates/cli` | `zk-sentinel` binary: `init`, `check`, `report`. |
| `soroban-zk-sentinel-reference` | `reference` | Correct reference verifier and toy privacy pool (test subjects). |
| `soroban-zk-sentinel-corpus` | `corpus` | 20 synthetic flawed cases, runner and summary. |

Dependencies point one way: `core` <- adapters, `checks`, `lint` <- `corpus` <- `cli`.

## Data flow of a runtime check

1. A **fixture** (valid proof, public inputs, metadata) comes from the toy prover or from data.
2. A **target** wraps a contract: `VerifierTarget` (`verify(proof, inputs)`) or `PoolTarget` (deposit, withdraw, queries). `SorobanContractTarget` invokes through `try_invoke_contract` and classifies the outcome (accepted, returned false, contract error, host error, untyped panic) using error codes, diagnostic events and panic messages.
3. The **baseline** runs first. If the valid proof is rejected, only a baseline finding is produced and the attack checks are recorded as skipped.
4. **Planners** in `core` produce bounded, seeded mutation lists using the adapter's layout and semantics. Mutations equal to the valid input or to each other are dropped; kinds the adapter cannot make meaningful are returned as unsupported.
5. Each check returns a `CampaignOutput`: check records (executed, skipped, unsupported with reasons), findings, and statistics.
6. The CLI or caller assembles a `Report` and renders Markdown, JSON or SARIF. Reports are sorted and deterministic.

## Findings

Five classes: confirmed runtime violation, static warning, heuristic suspicion, manual checklist item, unsupported or unexecuted check. Each finding has a rule ID, severity, confidence, requirement IDs, vulnerability class, optional location, evidence, reproduction (seed, input, command) and fix hint. The schema is versioned (`1.0.0`) and rejects unknown fields and versions.

## Rule IDs

Runtime: `ZKS-BASELINE-REJECTED`, `ZKS-PROOF-MUTATION-ACCEPTED`, `ZKS-INPUT-MUTATION-ACCEPTED`, `ZKS-INPUT-NONCANONICAL-ACCEPTED`, `ZKS-VERIFIER-PANIC`, `ZKS-POOL-BASELINE-REJECTED`, `ZKS-NULLIFIER-REUSE`, `ZKS-NULLIFIER-ALIAS-ACCEPTED`, `ZKS-ROOT-UNKNOWN-ACCEPTED`, `ZKS-ROOT-STALE-ACCEPTED`, `ZKS-ROOT-HISTORY-UNBOUNDED`, `ZKS-PROOF-UNBOUND-RECIPIENT`, `ZKS-PROOF-UNBOUND-AMOUNT`, `ZKS-NULLIFIER-BURNED-BY-FAILURE`, `ZKS-PROOF-MALLEABLE-REPLAY`, `ZKS-POOL-INVALID-PROOF-ACCEPTED`, `ZKS-AMOUNT-NONPOSITIVE-ACCEPTED`, `ZKS-VK-MISMATCH`, `ZKS-BUDGET-EXCEEDED`, `ZKS-FUZZ-ACCEPTED-MUTATION`.
Static: `ZKS-VK-UNCONSTRAINED-INPUT`, `ZKS-LINT-MISSING-AUTH`, `ZKS-LINT-UNCHECKED-VERIFY`, `ZKS-LINT-PANIC-ON-INPUT`, `ZKS-LINT-UNUSED-PUBLIC-INPUT`.

## Byte encodings (Groth16/BN254)

From soroban-sdk 29.0.1 and checked against arkworks: G1 is `be(X) || be(Y)` (64 bytes); G2 coordinates are `be(c1) || be(c0)` (128 bytes); the point at infinity is all zero bytes; the two top flag bits must be clear; coordinates must be below the base-field modulus; G1 must be on the curve; G2 must also be in the prime-order subgroup; scalars are 32-byte big-endian and the verifier must reject values at or above the scalar modulus. Proof = `A(64) || B(128) || C(64)` = 256 bytes. Key = `alpha(64) || beta(128) || gamma(128) || delta(128) || IC[n](64 each)`. Key fingerprint = SHA-256 of `"zk-sentinel/groth16-bn254/vk/v1"` followed by the canonical key bytes.

## Safety properties of the tool itself

Inputs are size-bounded, mutation and fuzz counts are bounded, source nesting is bounded and analysed on a large-stack thread, symlinks are not followed, no network is used, fixtures are data, and hostile input returns typed errors. The hostile-input tests include a case that crashed the lint with a stack overflow before the guard existed.
