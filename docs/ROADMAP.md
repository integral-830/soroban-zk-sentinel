# Roadmap

The work left is broken into 149 small issues in `docs/ISSUES_BACKLOG.md`, generated from `docs/issues/backlog.json`. Every issue lists the issues that block it; work in dependency order and never start an issue whose blockers are not merged into `main`.

## What to do next (in this order)

1. **Decide the license** (ZKS-I001) and add it (ZKS-I002); enable private vulnerability reporting (ZKS-I005). These gate accepting outside contributions.
2. **Add CI** (ZKS-I011 to ZKS-I013) and run `cargo audit` (ZKS-I015). Add badges only after the workflow has passed on main (ZKS-I021).
3. **Get a Wasm build working** (ZKS-I044 to ZKS-I046). Every budget number and every claim about deployed behaviour depends on it.
4. **Prove SARIF in GitHub code scanning** (ZKS-I027) and **run the cargo-fuzz scaffold** (ZKS-I108, ZKS-I109). Both are Must-level acceptance items that were only partly verified.
5. **Research UltraHonk and RISC Zero** (ZKS-I056, ZKS-I073) so the adapter issues can start.

Many issues are independent of these and can be taken in parallel (documentation, lint rules, tests, research). Labels show difficulty, priority, area and whether an issue is a good first issue.

## Milestones

| Milestone | Goal | Issues | Range |
|---|---|---|---|
| M0 Governance | License, disclosure contact, maintainer and community files | 10 | ZKS-I001 to ZKS-I010 |
| M1 CI and hygiene | Workflow, audit, dependency policy, reproducibility checks | 13 | ZKS-I011 to ZKS-I023 |
| M2 Reporting | Rule registry, JSON Schema, SARIF verified on GitHub, richer reports | 8 | ZKS-I024 to ZKS-I031 |
| M3 CLI and configuration | Target and fixture configuration, runtime options, rule listing | 12 | ZKS-I032 to ZKS-I043 |
| M4 Wasm targets | Build and test deployed Wasm, runtime mode in the CLI for user contracts | 12 | ZKS-I044 to ZKS-I055 |
| M5 UltraHonk backend | Research, adapter, fixtures and campaign for UltraHonk | 17 | ZKS-I056 to ZKS-I072 |
| M6 RISC Zero backend | Research, adapter, fixtures and campaign for RISC Zero Groth16 | 13 | ZKS-I073 to ZKS-I085 |
| M7 Conformance and coverage | One conformance suite for every backend, coverage measurement | 9 | ZKS-I086 to ZKS-I094 |
| M8 Check gaps | Chain and contract binding, accounting property, upgrade and privacy rules | 13 | ZKS-I095 to ZKS-I107 |
| M9 Fuzzing | Run cargo-fuzz, seed corpus, structure-aware fuzzing | 7 | ZKS-I108 to ZKS-I114 |
| M10 Static analysis | More lint rules, false-positive audit on real contracts | 8 | ZKS-I115 to ZKS-I122 |
| M11 Keys and budgets | Key analysis, fingerprint freezing, worst-case budgets, benchmarks | 11 | ZKS-I123 to ZKS-I133 |
| M12 Corpus | Real fixed bugs, generated case pages, coverage of taxonomy classes | 4 | ZKS-I134 to ZKS-I137 |
| M13 Documentation | Tutorials, traceability, threat model, limitations, FAQ | 8 | ZKS-I138 to ZKS-I145 |
| M14 Release readiness | Action, protocol status, release checklist | 4 | ZKS-I146 to ZKS-I149 |

## Definition of a first alpha release (v0.1.0)

- License chosen and added; CI green on main; `cargo audit` clean or advisories documented.
- Wasm targets supported by the harness; budget numbers measured on Wasm.
- SARIF upload verified; cargo-fuzz scaffold verified for 60 seconds.
- At least two backends have adapters and pass the conformance suite (FR-03 "Must").
- Chain and contract binding checks implemented (FR-16).
- A tutorial for Groth16 from install to first report, measured under ten minutes.
- README badges only for workflows that exist and pass.

The release checklist is ZKS-I149.

## Principles for choosing work

- Prefer small patches with tests. Prefer research issues before adapter code.
- Do not widen scope while a Must item is partial.
- Every new check must say what it cannot see.
- Do not let an issue grow: split it instead of stacking dependent work in one pull request.
