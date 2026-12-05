# Roadmap

The work left is broken into small issues in `docs/ISSUES_BACKLOG.md` (36 items, generated from `docs/issues/backlog.json`). Milestones are ordered by value and by dependency.

## What to do next (in this order)

1. **Decide the license** (ZKS-I33) and enable private vulnerability reporting (ZKS-I36). Both gate accepting outside contributions.
2. **Add CI** (ZKS-I22) and run `cargo audit` (ZKS-I23). Only then add badges.
3. **Get a Wasm build working** (ZKS-I08, I09). Every budget number and every claim about deployed behaviour depends on it.
4. **Prove SARIF in GitHub code scanning** (ZKS-I24) and **run the cargo-fuzz scaffold** (ZKS-I12). Both are Must-level acceptance items that were only partly verified.
5. **Research UltraHonk and RISC Zero** (ZKS-I01, I04) so the adapter issues can start.

## Milestones

| Milestone | Goal | Issues |
|---|---|---|
| M1 Backends | UltraHonk and RISC Zero adapters, one conformance suite across all adapters | ZKS-I01 to I07 |
| M2 Wasm targets | Test deployed Wasm, runtime mode in the CLI for user contracts | ZKS-I08 to I11 |
| M3 Fuzzing | Run cargo-fuzz, seed corpus, accounting property test | ZKS-I12 to I14 |
| M4 Check gaps | Chain/contract binding, upgrade paths, privacy-mode rule, storage growth, lint improvements | ZKS-I15 to I21 |
| M5 CI and developer experience | Workflow, audit, SARIF upload, Action and pre-commit hook, tutorials, schema | ZKS-I22 to I28 |
| M6 Corpus expansion | Resource exhaustion, privacy claim, real already-fixed bugs, corpus gate in CI | ZKS-I29 to I32 |
| M7 Release readiness | License, names, protocol status, disclosure contact | ZKS-I33 to I36 |

## Definition of a first alpha release (v0.1.0)

- License chosen and added; CI green on main; `cargo audit` clean or advisories documented.
- Wasm targets supported by the harness; budget numbers measured on Wasm.
- SARIF upload verified; cargo-fuzz scaffold verified for 60 seconds.
- At least two backends have adapters and pass the conformance suite (FR-03 "Must").
- Chain and contract binding check implemented (FR-16).
- A tutorial for Groth16 from install to first report, measured under ten minutes.
- README badges only for workflows that exist and pass.

## Principles for choosing work

- Prefer small patches with tests. Prefer research issues before adapter code.
- Do not widen scope while a Must item is partial.
- Every new check must say what it cannot see.
