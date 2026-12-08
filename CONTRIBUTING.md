# Contributing to Soroban ZK Sentinel

Soroban ZK Sentinel is pre-alpha, open-source pre-audit testing for Stellar ZK verifier contracts. It is not an audit tool and never calls a clean run secure. Contributions that keep that honesty are very welcome.

**License status:** no license has been selected yet (see ZKS-I001 and ZKS-I002 in `docs/ISSUES_BACKLOG.md`). The maintainer must add one before outside contributions are merged. Until then, open issues and discussions freely, and hold off on pull requests unless the maintainer has told you otherwise.

## Where to start

1. Read `docs/STATUS.md` (what exists), `docs/ROADMAP.md` (what comes next) and `docs/ARCHITECTURE.md` (how the crates fit).
2. Pick an open issue. Each one is small, has acceptance criteria, names the likely files and lists **the issues that block it**. Start with `good first issue` or `help-wanted`.
3. Requirement IDs (`FR-xx`, `NFR-xx`) refer to `docs/PROJECT_CONTEXT.md`. Reference them in your PR.

## Issues, dependencies and labels

- **Blockers come first.** If an issue says *Blocked by #N*, wait until #N is merged into `main` before you start. If a blocker is still open, comment and pick another issue. Do not build on someone else's unmerged branch and do not combine an issue with its blocker.
- **Claim before you start.** Comment on the issue and wait to be assigned so work is not duplicated. If you stop, say so.
- **One issue, one pull request, one small patch.** If the work is growing, stop and ask to split it.
- **Stay in scope.** Each issue lists the files it expects to change and a "Do not" list. Anything else needs agreement in the issue first.
- **Labels.** `difficulty: Easy | Medium | Hard | Expert`; `Priority: P0 | P1 | P2 | P3` (P0 first); `security: ...` (severity, or `false-positive`, `false-negative`, `soundness`, `threat-model` for detector-quality and modelling issues); `area: ...` (cryptography, groth16, soroban, verifier, pool, corpus, checks, static-analysis, fuzzing, cli, reporting, ci); type labels (`bug`, `enhancement`, `feature`, `documentation`, `refactor`, `performance`, `research`, `testing`, `regression`, `benchmark`, `reproducibility`, `coverage`); plus `good first issue` and `help-wanted`.
- **Open the pull request with the template** in `.github/pull_request_template.md`; maintainers review with `docs/PR_REVIEW_GUIDE.md`.

## Set up

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.97.1 with rustfmt and clippy). The first build of the Soroban dependencies is slow and large. If disk space is tight, build without debug info and incremental caches:

```bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
```

Run the three checks every change must pass:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Also run `cargo audit` if you changed dependencies. `cargo test` writes `test_snapshots/` directories; they are git-ignored, do not commit them.

Try the tool:

```bash
cargo run -p soroban-zk-sentinel-cli -- check --crate-path examples/sample-registry
cargo run -p soroban-zk-sentinel-checks --example verifier_campaign
```

## How to submit a change

- **One small patch per pull request.** A patch is a review unit: one behaviour and the tests that validate it. Do not bundle milestones, refactors or formatting churn.
- **Tests are part of the change.** Include, where they apply: a positive case, a negative case, boundary values, hostile input, a regression case, determinism, and integration through real Soroban test invocation. A test plan without tests is not enough.
- **Commit messages** use Conventional Commit prefixes (`feat:`, `fix:`, `test:`, `docs:`, `refactor:`, `security:`, `build:`, `chore:`), a descriptive subject, and a body that names the requirement IDs, what changed, and the limitations.
- **Do not add `Co-authored-by` trailers.** If an AI tool helped, say so in the pull request description.
- **Style:** idiomatic safe Rust, explicit error types, a thin CLI over reusable libraries, backend-specific parsing inside adapters, no unnecessary dependencies, no custom cryptography, no unsafe code. Follow the existing style; the repository does not use code comments unless a convention requires them.
- Your PR description lists the exact commands you ran and their results, and the limitations of the change.

## Rules that protect the tool's honesty

- Never describe a clean run as secure, safe, audited or bug-free. Reports state what ran, what was skipped and what is unsupported, and that they are not an audit.
- Never silently skip a check. If an adapter or target cannot support something, record an `unsupported` or `skipped` check with a reason.
- Classify results precisely: confirmed runtime violation, static warning, heuristic suspicion, manual checklist item, or unsupported check.
- Backend-specific mutations must be semantically meaningful. Do not force a generic byte mutation onto a backend.
- Hostile input must produce a controlled error, never an uncontrolled panic, never `unwrap` or `expect` on attacker-controlled data. Bound input size, recursion, mutation counts and run time.
- No network by default. Fixtures are data, never executable code. Record seeds, versions and assumptions.
- Do not invent APIs, protocol behaviour, resource limits or benchmark results. If you are not sure, research it and cite the source in `docs/RESEARCH_LEDGER.md`, or open a research issue.
- A self-authored corpus score is not real-world recall, and contract tests do not prove circuit correctness.

## Common contributions

**Add a lint rule** (`crates/lint`): give it a rule ID, a failing sample and a passing sample, a location in the finding, and a fix hint. Check that the reference crate still produces no findings.

**Add a corpus case** (`corpus`): add the flawed contract and its fixed counterpart, an entry in `corpus/cases.json` with every required field, an `exploit_*` test that demonstrates the flaw without the kit, and a `kit_detects_*` test that asserts the expected rules on the vulnerable variant and no findings on the fixed one. Prefer synthetic cases or already-public fixed bugs with their source and license recorded.

**Add a check** (`crates/checks`): it must be seeded and bounded, return a `CampaignOutput` with check records, report unsupported cases explicitly, and be tested against a fake target with injected flaws and against the reference contracts through Soroban invocation.

**Add a backend adapter** (`adapters/`): research first (formats, versions, protocol requirements, license), then implement `ProofAdapter`, then plug it into the conformance suite.

## Security and disclosure

Do not publish a live, exploitable vulnerability in someone else's contract in an issue or pull request. Follow `SECURITY.md`. Never include secrets, private keys or private audit material.

## Working with AI agents

Agents should read `AGENTS.md` before acting. It contains the same rules in operational form: repository-first reconnaissance, research before code, patch-by-patch delivery with approval gates, commit and export discipline, and honest reporting.

## Definition of done

The change is small, has tests that fail without it, passes the three commands above, introduces no unrelated changes, keeps reports honest about coverage, and its PR text states exactly what was run and what remains.
