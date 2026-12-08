# Issue backlog

149 small, independently reviewable tasks for the remaining work, in 15 milestones. This file is generated from `docs/issues/backlog.json`; edit the JSON and run `python3 scripts/render_backlog.py`. Create the issues on GitHub with `scripts/create_issues.sh` (or `docs/AGENT_ISSUE_PROMPT.md`).

Requirement IDs refer to `docs/PROJECT_CONTEXT.md`. **Every issue lists the issues that block it. Do not start an issue until all its blockers are merged into `main`.**

## Index

| ID | Title | Milestone | Blocked by |
|---|---|---|---|
| ZKS-I001 | Decide the project license (maintainer decision) | M0 Governance | - |
| ZKS-I002 | Add the LICENSE file and update README and CONTRIBUTING | M0 Governance | ZKS-I001 |
| ZKS-I003 | Confirm redistribution terms of the vendored SARIF schema, or replace it | M0 Governance | ZKS-I001 |
| ZKS-I004 | Check availability of the repository slug, crate names and CLI name | M0 Governance | - |
| ZKS-I005 | Enable private vulnerability reporting and complete SECURITY.md | M0 Governance | - |
| ZKS-I006 | Write docs/MAINTAINERS.md (review and merge rules) | M0 Governance | - |
| ZKS-I007 | Add CODE_OF_CONDUCT.md | M0 Governance | - |
| ZKS-I008 | Add .editorconfig and .gitattributes | M0 Governance | - |
| ZKS-I009 | Add CHANGELOG.md skeleton and release-notes convention | M0 Governance | - |
| ZKS-I010 | Document the label taxonomy in docs/LABELS.md | M0 Governance | - |
| ZKS-I011 | Add the CI workflow with a formatting job | M1 CI and hygiene | - |
| ZKS-I012 | Add the clippy job to CI | M1 CI and hygiene | ZKS-I011 |
| ZKS-I013 | Add the test job to CI | M1 CI and hygiene | ZKS-I012 |
| ZKS-I014 | Cache cargo dependencies and set concurrency in CI | M1 CI and hygiene | ZKS-I013 |
| ZKS-I015 | Add a cargo audit job and record the first results | M1 CI and hygiene | ZKS-I011 |
| ZKS-I016 | Add cargo-deny configuration for licenses, bans and sources | M1 CI and hygiene | ZKS-I015, ZKS-I001 |
| ZKS-I017 | Add Dependabot configuration for cargo and GitHub Actions | M1 CI and hygiene | ZKS-I011 |
| ZKS-I018 | Run the corpus summary as a CI regression gate | M1 CI and hygiene | ZKS-I013 |
| ZKS-I019 | Fail CI when generated documents are out of date | M1 CI and hygiene | ZKS-I013 |
| ZKS-I020 | Verify the pinned toolchain with rustup in CI | M1 CI and hygiene | ZKS-I013 |
| ZKS-I021 | Add README badges for workflows that pass | M1 CI and hygiene | ZKS-I013 |
| ZKS-I022 | Add a pre-commit configuration for formatting and clippy | M1 CI and hygiene | - |
| ZKS-I023 | Measure and record time from clone to first report | M1 CI and hygiene | ZKS-I013 |
| ZKS-I024 | Add a central rule registry to core | M2 Reporting | - |
| ZKS-I025 | Publish a JSON Schema for the findings report | M2 Reporting | - |
| ZKS-I026 | Validate real reports against the published schema in a test | M2 Reporting | ZKS-I025 |
| ZKS-I027 | Verify SARIF upload to GitHub code scanning | M2 Reporting | ZKS-I013 |
| ZKS-I028 | Fix SARIF problems found by the GitHub upload | M2 Reporting | ZKS-I027 |
| ZKS-I029 | Add partialFingerprints to SARIF results | M2 Reporting | ZKS-I027 |
| ZKS-I030 | Add a coverage summary table to the Markdown report | M2 Reporting | - |
| ZKS-I031 | Record toolchain and dependency versions in report metadata | M2 Reporting | - |
| ZKS-I032 | Add `zk-sentinel rules` to list every rule | M3 CLI and configuration | ZKS-I024 |
| ZKS-I033 | Add `zk-sentinel explain <RULE-ID>` | M3 CLI and configuration | ZKS-I032 |
| ZKS-I034 | Add a test matrix for exit codes | M3 CLI and configuration | - |
| ZKS-I035 | Parse a [target.verifier] section in the configuration | M3 CLI and configuration | - |
| ZKS-I036 | Parse a [target.pool] section in the configuration | M3 CLI and configuration | ZKS-I035 |
| ZKS-I037 | Make the recipient scalar encoding configurable | M3 CLI and configuration | ZKS-I036 |
| ZKS-I038 | Make the amount scalar encoding configurable | M3 CLI and configuration | ZKS-I036 |
| ZKS-I039 | Parse a [fixture] section pointing at a valid-proof file | M3 CLI and configuration | - |
| ZKS-I040 | Load valid-proof fixtures from JSON with strict bounds | M3 CLI and configuration | ZKS-I039 |
| ZKS-I041 | Document the fixture JSON format with an example | M3 CLI and configuration | ZKS-I040 |
| ZKS-I042 | Make binding checks consult the declared public-input schema | M3 CLI and configuration | - |
| ZKS-I043 | Write docs/CONFIG.md describing every configuration key | M3 CLI and configuration | ZKS-I036, ZKS-I039 |
| ZKS-I044 | Document the Wasm toolchain setup | M4 Wasm targets | - |
| ZKS-I045 | Add scripts/build_wasm.sh for the reference and corpus contracts | M4 Wasm targets | ZKS-I044 |
| ZKS-I046 | Create SorobanContractTarget from Wasm bytes | M4 Wasm targets | ZKS-I045 |
| ZKS-I047 | Test that native and Wasm runs give the same findings | M4 Wasm targets | ZKS-I046 |
| ZKS-I048 | Create SorobanPoolTarget from Wasm bytes | M4 Wasm targets | ZKS-I046 |
| ZKS-I049 | Verify panic versus host-trap classification on Wasm | M4 Wasm targets | ZKS-I046 |
| ZKS-I050 | Measure budgets on Wasm and update the caveat | M4 Wasm targets | ZKS-I046, ZKS-I048 |
| ZKS-I051 | Record native versus Wasm resource numbers in the docs | M4 Wasm targets | ZKS-I050 |
| ZKS-I052 | Run the corpus summary against Wasm builds | M4 Wasm targets | ZKS-I048, ZKS-I047 |
| ZKS-I053 | CLI: build the verifier target from the configuration and a Wasm file | M4 Wasm targets | ZKS-I035, ZKS-I046, ZKS-I040 |
| ZKS-I054 | CLI: build the pool target from the configuration and a Wasm file | M4 Wasm targets | ZKS-I036, ZKS-I048, ZKS-I053 |
| ZKS-I055 | CLI: replace the 'runtime campaigns skipped' record when a target is given | M4 Wasm targets | ZKS-I053 |
| ZKS-I056 | Research: UltraHonk verifier source, tag, license and tool versions | M5 UltraHonk backend | - |
| ZKS-I057 | Research: UltraHonk proof layout and sizes | M5 UltraHonk backend | ZKS-I056 |
| ZKS-I058 | Research: UltraHonk public-input order and canonical encoding | M5 UltraHonk backend | ZKS-I056 |
| ZKS-I059 | Research: UltraHonk verification key layout and canonical form | M5 UltraHonk backend | ZKS-I056 |
| ZKS-I060 | Research: protocol host functions and cost of UltraHonk verification | M5 UltraHonk backend | ZKS-I056 |
| ZKS-I061 | Research: reproducible generation of UltraHonk test proofs | M5 UltraHonk backend | ZKS-I056 |
| ZKS-I062 | Create the adapters/ultrahonk crate skeleton | M5 UltraHonk backend | ZKS-I056 |
| ZKS-I063 | UltraHonk: proof layout and encoding validation | M5 UltraHonk backend | ZKS-I057, ZKS-I062 |
| ZKS-I064 | UltraHonk: scalar modulus and public-input size | M5 UltraHonk backend | ZKS-I058, ZKS-I062 |
| ZKS-I065 | UltraHonk: supported mutations and the explicit unsupported list | M5 UltraHonk backend | ZKS-I063 |
| ZKS-I066 | UltraHonk: key parsing and fingerprint | M5 UltraHonk backend | ZKS-I059, ZKS-I062 |
| ZKS-I067 | UltraHonk: reproducible fixture generation script | M5 UltraHonk backend | ZKS-I061, ZKS-I062 |
| ZKS-I068 | UltraHonk: commit the fixture with provenance metadata | M5 UltraHonk backend | ZKS-I067 |
| ZKS-I069 | UltraHonk: register the upstream verifier in the test environment | M5 UltraHonk backend | ZKS-I060, ZKS-I068 |
| ZKS-I070 | UltraHonk: valid-proof baseline through Soroban | M5 UltraHonk backend | ZKS-I069, ZKS-I063 |
| ZKS-I071 | UltraHonk: mutation campaign sanity test | M5 UltraHonk backend | ZKS-I070, ZKS-I065 |
| ZKS-I072 | CLI: select the UltraHonk adapter from the configuration | M5 UltraHonk backend | ZKS-I063 |
| ZKS-I073 | Research: RISC Zero Groth16 verifier source, tag and license | M6 RISC Zero backend | - |
| ZKS-I074 | Research: RISC Zero seal, journal and image ID formats | M6 RISC Zero backend | ZKS-I073 |
| ZKS-I075 | Research: claim digest, control root and public inputs | M6 RISC Zero backend | ZKS-I073 |
| ZKS-I076 | Research: reproducible generation of RISC Zero test receipts | M6 RISC Zero backend | ZKS-I073 |
| ZKS-I077 | Create the adapters/risc0-groth16 crate skeleton | M6 RISC Zero backend | ZKS-I073 |
| ZKS-I078 | RISC Zero: seal layout and encoding validation | M6 RISC Zero backend | ZKS-I074, ZKS-I077 |
| ZKS-I079 | RISC Zero: public inputs (claim) encoding and size | M6 RISC Zero backend | ZKS-I075, ZKS-I077 |
| ZKS-I080 | RISC Zero: supported mutations and the explicit unsupported list | M6 RISC Zero backend | ZKS-I078 |
| ZKS-I081 | RISC Zero: reproducible fixture and provenance | M6 RISC Zero backend | ZKS-I076, ZKS-I077 |
| ZKS-I082 | RISC Zero: register the upstream verifier in the test environment | M6 RISC Zero backend | ZKS-I073, ZKS-I081 |
| ZKS-I083 | RISC Zero: valid-receipt baseline through Soroban | M6 RISC Zero backend | ZKS-I082, ZKS-I078 |
| ZKS-I084 | RISC Zero: mutation campaign sanity test | M6 RISC Zero backend | ZKS-I083, ZKS-I080, ZKS-I079 |
| ZKS-I085 | CLI: select the RISC Zero adapter from the configuration | M6 RISC Zero backend | ZKS-I078 |
| ZKS-I086 | Extract a reusable verifier conformance function | M7 Conformance and coverage | - |
| ZKS-I087 | Run the conformance function for Groth16 | M7 Conformance and coverage | ZKS-I086 |
| ZKS-I088 | Conformance: assert that unsupported checks are reported, never hidden | M7 Conformance and coverage | ZKS-I086 |
| ZKS-I089 | Conformance: UltraHonk | M7 Conformance and coverage | ZKS-I086, ZKS-I071 |
| ZKS-I090 | Conformance: RISC Zero | M7 Conformance and coverage | ZKS-I086, ZKS-I084 |
| ZKS-I091 | Document and script line-coverage measurement | M7 Conformance and coverage | ZKS-I013 |
| ZKS-I092 | Record the baseline coverage per crate | M7 Conformance and coverage | ZKS-I091 |
| ZKS-I093 | Add tests for the least-covered paths in the lint crate | M7 Conformance and coverage | ZKS-I092 |
| ZKS-I094 | Add tests for the least-covered paths in the checks crate | M7 Conformance and coverage | ZKS-I092 |
| ZKS-I095 | Toy prover: circuit shape with chain and contract identifier inputs | M8 Check gaps | - |
| ZKS-I096 | ProofFactory carries chain and contract context | M8 Check gaps | ZKS-I095 |
| ZKS-I097 | Check chain identifier binding | M8 Check gaps | ZKS-I096, ZKS-I042 |
| ZKS-I098 | Check contract identifier binding | M8 Check gaps | ZKS-I096, ZKS-I042 |
| ZKS-I099 | Corpus case: pool ignores the chain identifier | M8 Check gaps | ZKS-I097 |
| ZKS-I100 | Corpus case: pool ignores the contract identifier | M8 Check gaps | ZKS-I098, ZKS-I099 |
| ZKS-I101 | Write the pool conservation model | M8 Check gaps | - |
| ZKS-I102 | Randomized accounting property test | M8 Check gaps | ZKS-I101 |
| ZKS-I103 | Corpus case: pool can pay out more than was deposited | M8 Check gaps | ZKS-I102 |
| ZKS-I104 | Research: patterns for upgrade and key-rotation guardrails | M8 Check gaps | - |
| ZKS-I105 | Lint: report upgrade and key-change paths without guardrails | M8 Check gaps | ZKS-I104 |
| ZKS-I106 | Research: what 'privacy mode' means per backend (FR-18) | M8 Check gaps | - |
| ZKS-I107 | Corpus case or manual entry for a false privacy claim | M8 Check gaps | ZKS-I106 |
| ZKS-I108 | Make the cargo-fuzz scaffold build against the reference verifier | M9 Fuzzing | - |
| ZKS-I109 | Run the fuzz target for 60 seconds and record the result | M9 Fuzzing | ZKS-I108 |
| ZKS-I110 | Run a short fuzz job in scheduled CI | M9 Fuzzing | ZKS-I109, ZKS-I013 |
| ZKS-I111 | Export accepted-mutation inputs of corpus cases as fuzz seeds | M9 Fuzzing | - |
| ZKS-I112 | Replay a seed directory before random fuzzing | M9 Fuzzing | ZKS-I111 |
| ZKS-I113 | Fuzz: use adapter point variants for structure-aware mutations | M9 Fuzzing | - |
| ZKS-I114 | Document the fuzzing workflow | M9 Fuzzing | ZKS-I109 |
| ZKS-I115 | Lint: panic!, unreachable! and todo! reachable from entrypoints | M10 Static analysis | - |
| ZKS-I116 | Lint: analyse expressions inside macro bodies | M10 Static analysis | - |
| ZKS-I117 | Lint: unbounded persistent storage growth | M10 Static analysis | - |
| ZKS-I118 | Lint: persistent writes without extend_ttl | M10 Static analysis | - |
| ZKS-I119 | Lint: require_auth on an argument instead of the stored admin | M10 Static analysis | - |
| ZKS-I120 | Run the lint on open-source Soroban contracts and record false positives | M10 Static analysis | - |
| ZKS-I121 | Lint: exact line and column tests for every rule | M10 Static analysis | - |
| ZKS-I122 | Document each lint rule with a failing and a passing example | M10 Static analysis | ZKS-I024 |
| ZKS-I123 | Freeze the Groth16 key fingerprint with known-answer tests | M11 Keys and budgets | - |
| ZKS-I124 | Document the canonical key representation and fingerprint | M11 Keys and budgets | - |
| ZKS-I125 | Check the key's input count against the configured public inputs | M11 Keys and budgets | ZKS-I042 |
| ZKS-I126 | Detect degenerate Groth16 keys | M11 Keys and budgets | - |
| ZKS-I127 | Research: obtain a circom key with an unused public input | M11 Keys and budgets | - |
| ZKS-I128 | Commit the circom key fixture with provenance | M11 Keys and budgets | ZKS-I127 |
| ZKS-I129 | Corpus case: key with an unconstrained public input | M11 Keys and budgets | ZKS-I128 |
| ZKS-I130 | Generate worst-case budget fixtures | M11 Keys and budgets | - |
| ZKS-I131 | Corpus case: cost grows with attacker input | M11 Keys and budgets | ZKS-I130 |
| ZKS-I132 | Benchmark the mutation campaign runtime | M11 Keys and budgets | - |
| ZKS-I133 | Reduce the corpus summary runtime without changing results | M11 Keys and budgets | - |
| ZKS-I134 | Research: public fixed ZK bugs that map to Soroban verifier or pool logic | M12 Corpus | - |
| ZKS-I135 | Corpus: template and checklist for adding a real fixed-bug case | M12 Corpus | ZKS-I134 |
| ZKS-I136 | Generate a documentation page per corpus case | M12 Corpus | - |
| ZKS-I137 | Report taxonomy classes without a corpus case | M12 Corpus | - |
| ZKS-I138 | Tutorial: Groth16 from install to first report | M13 Documentation | - |
| ZKS-I139 | Tutorial: write a pool harness for your own contract | M13 Documentation | ZKS-I036 |
| ZKS-I140 | Tutorial: add a corpus case | M13 Documentation | - |
| ZKS-I141 | Requirement traceability table (FR to code to tests) | M13 Documentation | - |
| ZKS-I142 | Write docs/THREAT_MODEL.md from the project context | M13 Documentation | - |
| ZKS-I143 | Consolidate 'what this tool cannot see' in one page | M13 Documentation | - |
| ZKS-I144 | FAQ: why checks are skipped or unsupported, and what native means | M13 Documentation | - |
| ZKS-I145 | Documentation: using SARIF output in GitHub Actions | M13 Documentation | ZKS-I027 |
| ZKS-I146 | Provide a GitHub Action wrapper | M14 Release readiness | ZKS-I013, ZKS-I027 |
| ZKS-I147 | Research: current mainnet protocol and ZK host-function status | M14 Release readiness | - |
| ZKS-I148 | Update report assumptions after the protocol check | M14 Release readiness | ZKS-I147 |
| ZKS-I149 | Write docs/RELEASING.md | M14 Release readiness | ZKS-I002, ZKS-I013, ZKS-I005 |

## M0 Governance

### ZKS-I001: Decide the project license (maintainer decision)

- Labels: difficulty: Easy, Priority: P0, documentation
- Requirements: NFR-10
- Blocked by: none

No license is selected, so outside contributions would have unclear terms. The maintainer reviews Apache-2.0 versus MIT, dependency compatibility (arkworks MIT/Apache, soroban-sdk Apache-2.0) and contribution goals, then records the decision in this issue.

What to do:

1. Compare Apache-2.0 and MIT against the dependency licenses listed by `cargo tree`.
2. Write the decision and the reasoning as a comment on this issue.
3. Do not add the LICENSE file here; that is the next issue.

Acceptance criteria:

- [ ] A decision comment names the license and the reasons
- [ ] No repository files changed

### ZKS-I002: Add the LICENSE file and update README and CONTRIBUTING

- Labels: difficulty: Easy, Priority: P0, documentation, good first issue
- Requirements: NFR-10
- Blocked by: ZKS-I001
- Likely files: `LICENSE`, `README.md`, `CONTRIBUTING.md`, `crates/core/tests/docs.rs`

Add the chosen license text and replace the 'not yet selected' statements.

What to do:

1. Add `LICENSE` with the exact text of the chosen license.
2. Replace the License section in `README.md`.
3. Remove the license-status paragraph from `CONTRIBUTING.md` and the docs test assertion that expects it.

Acceptance criteria:

- [ ] LICENSE present and matches the decision
- [ ] README and CONTRIBUTING no longer say the license is unselected
- [ ] `cargo test -p soroban-zk-sentinel-core --test docs` passes after updating its expectations

### ZKS-I003: Confirm redistribution terms of the vendored SARIF schema, or replace it

- Labels: difficulty: Medium, Priority: P1, research, testing, area: reporting
- Requirements: NFR-10
- Blocked by: ZKS-I001
- Likely files: `crates/core/tests/data/`, `crates/core/tests/render.rs`

`crates/core/tests/data/sarif-schema-2.1.0.json` is test data copied from the OASIS sarif-spec repository; its redistribution terms were not reviewed.

What to do:

1. Read the OASIS sarif-spec repository license and the schema file header.
2. If redistribution is allowed, record the terms in `crates/core/tests/data/README.md`.
3. If not, fetch the schema in a documented, opt-in test step instead of vendoring it, keeping the default test run offline.

Acceptance criteria:

- [ ] Terms recorded or file replaced with an offline-safe alternative
- [ ] `cargo test -p soroban-zk-sentinel-core --test render` still validates SARIF

### ZKS-I004: Check availability of the repository slug, crate names and CLI name

- Labels: difficulty: Easy, Priority: P2, research, good first issue, help-wanted
- Requirements: NFR-10
- Blocked by: none

Nothing in the project claims the slug, crate names (`soroban-zk-sentinel-*`), binary name `zk-sentinel`, domain or trademark are free.

What to do:

1. Check the GitHub slug, crates.io names and common package registries.
2. Check for obvious trademark conflicts and note the date of each check.
3. Report findings in a comment; do not rename anything.

Acceptance criteria:

- [ ] A dated report lists each name checked and the result
- [ ] No files changed

### ZKS-I005: Enable private vulnerability reporting and complete SECURITY.md

- Labels: difficulty: Easy, Priority: P0, documentation, security: High
- Requirements: NFR-11
- Blocked by: none
- Likely files: `SECURITY.md`

SECURITY.md has no working contact. Enable GitHub private vulnerability reporting (or a monitored address) and fill in the contact section.

What to do:

1. Enable private vulnerability reporting in the repository settings (maintainer).
2. Replace the placeholder contact text in `SECURITY.md`.
3. Send a test report from a second account and confirm it arrives.

Acceptance criteria:

- [ ] SECURITY.md contains a working contact
- [ ] A test report was received

### ZKS-I006: Write docs/MAINTAINERS.md (review and merge rules)

- Labels: difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: none
- Likely files: `docs/MAINTAINERS.md`, `CONTRIBUTING.md`

Document how maintainers review and merge: required checks, who may merge, merge strategy that never adds Co-authored-by trailers, and how to handle security-sensitive changes.

What to do:

1. Base it on `CONTRIBUTING.md` and `docs/PR_REVIEW_GUIDE.md`.
2. Describe rebase-and-merge as the default and explain why squash merges are avoided.
3. Link it from CONTRIBUTING.md.

Acceptance criteria:

- [ ] docs/MAINTAINERS.md exists and is linked
- [ ] No behaviour or code changes

### ZKS-I007: Add CODE_OF_CONDUCT.md

- Labels: difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: none
- Likely files: `CODE_OF_CONDUCT.md`, `README.md`, `CONTRIBUTING.md`

Add a standard contributor code of conduct and the enforcement contact.

What to do:

1. Use the Contributor Covenant text unmodified except for the contact.

Acceptance criteria:

- [ ] File added and linked from README and CONTRIBUTING
- [ ] Contact points to the same channel as SECURITY.md or a stated alternative

### ZKS-I008: Add .editorconfig and .gitattributes

- Labels: difficulty: Easy, Priority: P3, enhancement, good first issue, help-wanted
- Requirements: NFR-09
- Blocked by: none
- Likely files: `.editorconfig`, `.gitattributes`

Keep line endings and indentation consistent across platforms so patches apply cleanly everywhere.

What to do:

1. Add `.editorconfig` matching rustfmt (4 spaces, LF, final newline).
2. Add `.gitattributes` with `* text=auto eol=lf` and mark generated files `linguist-generated`.
3. Run `cargo fmt --all -- --check` to confirm nothing changes.

Acceptance criteria:

- [ ] Files added
- [ ] `git ls-files --eol` shows LF for all tracked text files

### ZKS-I009: Add CHANGELOG.md skeleton and release-notes convention

- Labels: difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: none
- Likely files: `CHANGELOG.md`, `CONTRIBUTING.md`

Create a changelog following Keep a Changelog, with an Unreleased section and a note on referencing requirement IDs.

What to do:

1. Add `CHANGELOG.md` with an Unreleased section.
2. Document in `CONTRIBUTING.md` that user-visible changes add an entry.

Acceptance criteria:

- [ ] CHANGELOG.md exists
- [ ] CONTRIBUTING.md mentions it

### ZKS-I010: Document the label taxonomy in docs/LABELS.md

- Labels: difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: none
- Likely files: `docs/LABELS.md`, `CONTRIBUTING.md`

Explain what each label group means (difficulty, Priority, security, area, type) and how maintainers apply them.

What to do:

1. Use the label list in `scripts/create_issues.sh` as the source of truth.
2. Explain that `security: false-positive` and `security: false-negative` describe detector quality issues, and `security: soundness` describes issues that could make a report misleading.

Acceptance criteria:

- [ ] docs/LABELS.md lists every label with a one-line meaning
- [ ] Linked from CONTRIBUTING.md

## M1 CI and hygiene

### ZKS-I011: Add the CI workflow with a formatting job

- Labels: difficulty: Easy, Priority: P0, feature, area: ci, good first issue, help-wanted
- Requirements: FR-30
- Blocked by: none
- Likely files: `.github/workflows/ci.yml`

Create `.github/workflows/ci.yml` with one job that runs `cargo fmt --all -- --check`.

What to do:

1. Use `permissions: contents: read` at workflow level.
2. Pin the Rust toolchain to the version in `rust-toolchain.toml`.
3. Trigger on pull requests and pushes to `main`.

Acceptance criteria:

- [ ] Workflow passes on a fresh clone
- [ ] No secrets are used
- [ ] No README badge is added yet

### ZKS-I012: Add the clippy job to CI

- Labels: difficulty: Easy, Priority: P0, feature, area: ci, good first issue, help-wanted
- Requirements: FR-30
- Blocked by: ZKS-I011
- Likely files: `.github/workflows/ci.yml`

Add a job running `cargo clippy --workspace --all-targets --all-features -- -D warnings`.

What to do:

1. Reuse the toolchain setup from the formatting job.
2. Set `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_INCREMENTAL=0` to limit disk use.

Acceptance criteria:

- [ ] Job passes on main
- [ ] Job fails when a warning is introduced (show a test PR)

### ZKS-I013: Add the test job to CI

- Labels: difficulty: Medium, Priority: P0, feature, area: ci, help-wanted
- Requirements: FR-30
- Blocked by: ZKS-I012
- Likely files: `.github/workflows/ci.yml`

Add a job running `cargo test --workspace --all-features`. The Soroban dependencies are large, so keep the lean environment settings.

What to do:

1. Run with `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_INCREMENTAL=0`.
2. Set a job timeout (for example 45 minutes).
3. Upload nothing; keep the job read-only.

Acceptance criteria:

- [ ] All tests pass on main in CI
- [ ] The job stays under the timeout

### ZKS-I014: Cache cargo dependencies and set concurrency in CI

- Labels: difficulty: Easy, Priority: P2, performance, area: ci, good first issue, help-wanted
- Requirements: FR-30
- Blocked by: ZKS-I013
- Likely files: `.github/workflows/ci.yml`

Reduce CI time with a dependency cache and cancel superseded runs.

What to do:

1. Add a cache keyed on `Cargo.lock`.
2. Add a `concurrency` group that cancels in-progress runs for the same ref.

Acceptance criteria:

- [ ] Second run is measurably faster (record both times in the PR)
- [ ] Cache is not written from forks

### ZKS-I015: Add a cargo audit job and record the first results

- Labels: difficulty: Medium, Priority: P1, testing, area: ci, security: High
- Requirements: NFR-09
- Blocked by: ZKS-I011
- Likely files: `.github/workflows/ci.yml`, `docs/STATUS.md`

`cargo audit` was never run (it could not be installed in the original environment). Add a scheduled and PR job and record the results.

What to do:

1. Install a pinned `cargo-audit` version.
2. Run it with the lockfile.
3. Record any advisory and the decision to accept or fix it in `docs/STATUS.md`.

Acceptance criteria:

- [ ] Job runs on PRs and weekly
- [ ] STATUS.md records the first run and any accepted advisories

### ZKS-I016: Add cargo-deny configuration for licenses, bans and sources

- Labels: difficulty: Medium, Priority: P2, enhancement, area: ci, security: medium
- Requirements: NFR-09, NFR-10
- Blocked by: ZKS-I015, ZKS-I001
- Likely files: `deny.toml`, `.github/workflows/ci.yml`

Enforce an allowed-license list, ban duplicate or yanked crates, and restrict sources to crates.io.

What to do:

1. Add `deny.toml` using the chosen license policy.
2. Add a CI step running `cargo deny check`.

Acceptance criteria:

- [ ] `cargo deny check` passes on main
- [ ] A test PR adding a disallowed license fails

### ZKS-I017: Add Dependabot configuration for cargo and GitHub Actions

- Labels: difficulty: Easy, Priority: P3, enhancement, area: ci, good first issue, help-wanted
- Requirements: NFR-09
- Blocked by: ZKS-I011
- Likely files: `.github/dependabot.yml`

Keep dependencies and actions updated through reviewed pull requests.

What to do:

1. Add `.github/dependabot.yml` with weekly cargo and github-actions updates.
2. Limit open PRs to a small number.

Acceptance criteria:

- [ ] File added
- [ ] Config validates in the GitHub UI

### ZKS-I018: Run the corpus summary as a CI regression gate

- Labels: difficulty: Easy, Priority: P1, testing, regression, area: ci, area: corpus, good first issue, help-wanted
- Requirements: FR-26
- Blocked by: ZKS-I013
- Likely files: `.github/workflows/ci.yml`

The corpus summary test already asserts that every vulnerable case is detected and every fixed case is clean. Make that visible as its own job.

What to do:

1. Add a job running `cargo test -p soroban-zk-sentinel-corpus --test summary`.
2. Print the Markdown summary (with its self-authored notice) to the job log.

Acceptance criteria:

- [ ] Job passes
- [ ] The self-authored notice appears in the log

### ZKS-I019: Fail CI when generated documents are out of date

- Labels: difficulty: Easy, Priority: P2, reproducibility, area: ci, good first issue, help-wanted
- Requirements: FR-31
- Blocked by: ZKS-I013
- Likely files: `.github/workflows/ci.yml`

`docs/ISSUES_BACKLOG.md`, `scripts/create_issues.sh` and `docs/AUDIT_CHECKLIST.md` are generated. CI should regenerate them and fail on a diff.

What to do:

1. Run `python3 scripts/render_backlog.py` and `ZKS_REGENERATE_DOCS=1 cargo test -p soroban-zk-sentinel-core --test checklist`.
2. Fail if `git diff --exit-code` shows changes.

Acceptance criteria:

- [ ] A stale generated file makes the job fail (show a test PR)
- [ ] Fresh files pass

### ZKS-I020: Verify the pinned toolchain with rustup in CI

- Labels: difficulty: Medium, Priority: P1, reproducibility, area: ci
- Requirements: NFR-05
- Blocked by: ZKS-I013
- Likely files: `rust-toolchain.toml`, `.github/workflows/ci.yml`, `docs/STATUS.md`

`rust-toolchain.toml` was never exercised: the original verification used Ubuntu's packaged Rust 1.97.1. Prove the pinned channel installs and builds with rustup.

What to do:

1. Use `rustup show` in CI to confirm the active toolchain matches the file.
2. If 1.97.1 is not available from rustup, propose the nearest stable release in the PR and update `rust-toolchain.toml` and docs together.

Acceptance criteria:

- [ ] CI log shows the pinned toolchain from rustup
- [ ] Docs state which toolchain source was verified

### ZKS-I021: Add README badges for workflows that pass

- Labels: difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: ZKS-I013
- Likely files: `README.md`

Add a CI status badge only after the workflow has run green on main. Do not add coverage, release or security badges for workflows that do not exist.

What to do:

1. Add one badge that links to the workflow.
2. Verify it renders green.

Acceptance criteria:

- [ ] Badge present and green
- [ ] No badge for a workflow that does not exist

### ZKS-I022: Add a pre-commit configuration for formatting and clippy

- Labels: difficulty: Easy, Priority: P3, enhancement, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: none
- Likely files: `.pre-commit-config.yaml`, `CONTRIBUTING.md`

Provide an optional local hook so contributors catch formatting and lint errors before pushing.

What to do:

1. Add `.pre-commit-config.yaml` with local hooks for `cargo fmt --all -- --check` and `cargo clippy`.
2. Document installation in CONTRIBUTING.md.

Acceptance criteria:

- [ ] Hook runs locally and blocks a badly formatted commit
- [ ] CONTRIBUTING.md documents it

### ZKS-I023: Measure and record time from clone to first report

- Labels: difficulty: Medium, Priority: P2, benchmark, area: cli
- Requirements: FR-29
- Blocked by: ZKS-I013
- Likely files: `docs/STATUS.md`, `scripts/`

FR-29 asks for a first report in under ten minutes. Only the check duration was measured so far, not install time.

What to do:

1. Script clone, build and `check --crate-path examples/sample-registry` and time each step.
2. Record the numbers and the machine in `docs/STATUS.md`.

Acceptance criteria:

- [ ] Measured timings with hardware recorded
- [ ] The claim in docs matches the measurement

## M2 Reporting

### ZKS-I024: Add a central rule registry to core

- Labels: difficulty: Medium, Priority: P1, refactor, area: reporting
- Requirements: FR-24, FR-25
- Blocked by: none
- Likely files: `crates/core/src/rules.rs`, `crates/core/src/lib.rs`, `corpus/tests/cases_metadata.rs`

Rule IDs are string constants spread over several crates. Add one registry (rule ID, title, class, requirement IDs, default fix hint) in core and a test that every known rule is registered.

What to do:

1. Create `crates/core/src/rules.rs` with a static table.
2. Add a test in `corpus/tests/cases_metadata.rs` that every rule used by the checks and lint crates is in the table.
3. Do not change any existing rule ID or finding text.

Acceptance criteria:

- [ ] Registry covers all 25 existing rules
- [ ] The test fails if a rule constant is missing from the table
- [ ] No change to report output

### ZKS-I025: Publish a JSON Schema for the findings report

- Labels: difficulty: Medium, Priority: P2, documentation, area: reporting
- Requirements: FR-24, FR-31
- Blocked by: none
- Likely files: `schema/report-1.0.0.json`, `docs/ARCHITECTURE.md`

Describe report schema 1.0.0 as `schema/report-1.0.0.json` so integrations can validate reports.

What to do:

1. Write the schema to match `crates/core/src/report.rs` and `finding.rs`, including `additionalProperties: false`.
2. Document how it is versioned.

Acceptance criteria:

- [ ] Schema file committed
- [ ] It accepts a real report and rejects one with an unknown field

### ZKS-I026: Validate real reports against the published schema in a test

- Labels: difficulty: Easy, Priority: P2, testing, area: reporting, good first issue, help-wanted
- Requirements: FR-24
- Blocked by: ZKS-I025
- Likely files: `crates/core/tests/`

Make the schema a tested contract.

What to do:

1. Generate a report with findings, checks and metadata in a test.
2. Validate it with the `jsonschema` dev-dependency.
3. Add a negative test with an unknown field and a wrong schema version.

Acceptance criteria:

- [ ] Both tests pass
- [ ] Schema drift fails the build

### ZKS-I027: Verify SARIF upload to GitHub code scanning

- Labels: difficulty: Medium, Priority: P1, testing, area: reporting, area: ci
- Requirements: FR-24
- Blocked by: ZKS-I013
- Likely files: `docs/STATUS.md`

The SARIF output validates against the official schema but was never uploaded to GitHub.

What to do:

1. On a test repository, upload `zk-sentinel check --format sarif` output with the official upload action.
2. Record what GitHub accepts or rejects, with logs.

Acceptance criteria:

- [ ] Upload result and logs linked in the PR
- [ ] Any rejection is listed for the next issue

### ZKS-I028: Fix SARIF problems found by the GitHub upload

- Labels: difficulty: Medium, Priority: P1, bug, area: reporting
- Requirements: FR-24
- Blocked by: ZKS-I027
- Likely files: `crates/core/src/sarif.rs`, `crates/core/tests/render.rs`

Apply whatever fixes the upload test found (locations, rule metadata, size limits).

What to do:

1. Reproduce each rejection in a unit test first.
2. Fix it and keep the schema validation tests passing.

Acceptance criteria:

- [ ] Upload succeeds
- [ ] A regression test exists for each fix

### ZKS-I029: Add partialFingerprints to SARIF results

- Labels: difficulty: Medium, Priority: P2, enhancement, area: reporting
- Requirements: FR-24
- Blocked by: ZKS-I027
- Likely files: `crates/core/src/sarif.rs`

Stable fingerprints let GitHub de-duplicate alerts across runs.

What to do:

1. Compute a stable hash from rule ID, file, and a normalised message (no line numbers).
2. Add the value under `partialFingerprints` and test determinism.

Acceptance criteria:

- [ ] Fingerprint is identical across runs and unchanged when only line numbers move
- [ ] Schema validation still passes

### ZKS-I030: Add a coverage summary table to the Markdown report

- Labels: difficulty: Easy, Priority: P2, enhancement, area: reporting, good first issue, help-wanted
- Requirements: FR-25
- Blocked by: none
- Likely files: `crates/core/src/render.rs`, `crates/core/tests/render.rs`

Show counts of executed, skipped and unsupported checks near the top of the report.

What to do:

1. Add a small table before the detailed coverage section.
2. Add a test for counts and for the empty case.

Acceptance criteria:

- [ ] Counts are correct
- [ ] Report remains deterministic
- [ ] Existing render tests still pass

### ZKS-I031: Record toolchain and dependency versions in report metadata

- Labels: difficulty: Medium, Priority: P2, reproducibility, area: reporting
- Requirements: FR-25, FR-31
- Blocked by: none
- Likely files: `crates/cli/src/lib.rs`

Reports state the Soroban SDK version as a constant. Also record the rustc version and a hash of `Cargo.lock` when available, without failing when they are not.

What to do:

1. Add optional `assumptions` entries (never required).
2. Keep output deterministic for a given environment.

Acceptance criteria:

- [ ] Entries appear when available
- [ ] Missing values do not break reports

## M3 CLI and configuration

### ZKS-I032: Add `zk-sentinel rules` to list every rule

- Labels: difficulty: Easy, Priority: P2, feature, area: cli, good first issue, help-wanted
- Requirements: FR-29
- Blocked by: ZKS-I024
- Likely files: `crates/cli/src/lib.rs`, `crates/cli/tests/cli.rs`

Print rule ID, title, class and requirement IDs from the registry.

What to do:

1. Add the subcommand and an option for machine-readable JSON.
2. Test exit code and output.

Acceptance criteria:

- [ ] Lists all registered rules
- [ ] JSON output parses

### ZKS-I033: Add `zk-sentinel explain <RULE-ID>`

- Labels: difficulty: Easy, Priority: P3, feature, area: cli, good first issue, help-wanted
- Requirements: FR-29
- Blocked by: ZKS-I032
- Likely files: `crates/cli/src/lib.rs`, `crates/cli/tests/cli.rs`

Show the description and fix hint for one rule, and the checklist items that cite it.

What to do:

1. Look up the rule in the registry and the checklist.
2. Exit 2 with a clear message for unknown IDs.

Acceptance criteria:

- [ ] Known rule prints details
- [ ] Unknown rule exits 2

### ZKS-I034: Add a test matrix for exit codes

- Labels: difficulty: Easy, Priority: P2, testing, area: cli, good first issue, help-wanted
- Requirements: FR-29
- Blocked by: none
- Likely files: `crates/cli/tests/cli.rs`

Exit codes 0, 1 and 2 are documented in the usage text. Test each documented path.

What to do:

1. Add table-driven tests in `crates/cli/tests/cli.rs` covering each `--fail-on` level and each error class.

Acceptance criteria:

- [ ] Every documented exit code is asserted
- [ ] No production code changes

### ZKS-I035: Parse a [target.verifier] section in the configuration

- Labels: difficulty: Medium, Priority: P1, feature, area: cli, area: soroban
- Requirements: FR-02, FR-29
- Blocked by: none
- Likely files: `crates/core/src/config.rs`, `crates/core/tests/config.rs`

Allow the config to name the verifier entrypoint and argument style so runtime checks can later be built without Rust code. This issue only parses and validates.

What to do:

1. Add optional `[target.verifier]` with `function` (validated Soroban symbol) and `wasm` path fields.
2. Reuse the existing located-error mechanism (`file:line:column`).
3. Add valid, invalid, boundary and hostile-input tests.

Acceptance criteria:

- [ ] Errors point at the offending line and column
- [ ] Existing configs still parse

### ZKS-I036: Parse a [target.pool] section in the configuration

- Labels: difficulty: Medium, Priority: P1, feature, area: cli, area: pool
- Requirements: FR-02, FR-29
- Blocked by: ZKS-I035
- Likely files: `crates/core/src/config.rs`, `crates/core/tests/config.rs`

Name the pool functions (deposit, withdraw, is_spent, balance) and an optional payout failure hook. Parsing and validation only.

What to do:

1. Add `[target.pool]` fields with the existing defaults.
2. Validate function names with the same rule as `is_valid_function_name`.

Acceptance criteria:

- [ ] Located errors for bad names
- [ ] Defaults equal today's `PoolAbi::default()`

### ZKS-I037: Make the recipient scalar encoding configurable

- Labels: difficulty: Medium, Priority: P2, enhancement, area: pool, area: soroban
- Requirements: FR-16
- Blocked by: ZKS-I036
- Likely files: `crates/checks/src/soroban_pool.rs`, `crates/core/src/config.rs`

The pool target assumes recipient = sha256(xdr(address)) with the top three bits cleared. Add a named encoding option, keeping this as the default.

What to do:

1. Add an enum of named encodings and a second encoding for tests.
2. Do not change the default behaviour.

Acceptance criteria:

- [ ] Default output unchanged for the reference pool
- [ ] A test with the second encoding passes

### ZKS-I038: Make the amount scalar encoding configurable

- Labels: difficulty: Easy, Priority: P2, enhancement, area: pool, area: soroban, good first issue
- Requirements: FR-16
- Blocked by: ZKS-I036
- Likely files: `crates/corpus/src/factory.rs`, `crates/core/src/config.rs`

Amounts are currently a big-endian u128 scalar. Add a named option with that default.

What to do:

1. Add the option and one alternative encoding for tests.

Acceptance criteria:

- [ ] Defaults unchanged
- [ ] Alternative encoding tested

### ZKS-I039: Parse a [fixture] section pointing at a valid-proof file

- Labels: difficulty: Easy, Priority: P1, feature, area: cli, good first issue
- Requirements: FR-04
- Blocked by: none
- Likely files: `crates/core/src/config.rs`, `crates/core/tests/config.rs`

Allow the config to name a JSON fixture file. Parsing only: the loader is a separate issue.

What to do:

1. Add `[fixture] path` with located errors and tests.

Acceptance criteria:

- [ ] Valid and invalid forms tested
- [ ] Existing configs unaffected

### ZKS-I040: Load valid-proof fixtures from JSON with strict bounds

- Labels: difficulty: Medium, Priority: P1, feature, area: checks, security: medium
- Requirements: FR-04
- Blocked by: ZKS-I039
- Likely files: `crates/checks/src/fixture.rs`, `crates/checks/src/lib.rs`

Fixtures are data, never executable code. Define a JSON format (backend, proof hex, public inputs hex, protocol, source) and a loader that returns typed errors.

What to do:

1. Bound file size and number of inputs.
2. Reject unknown fields and non-hex data.
3. Round-trip test with the toy prover output.

Acceptance criteria:

- [ ] Hostile and oversize inputs return errors, never panics
- [ ] Round trip passes

### ZKS-I041: Document the fixture JSON format with an example

- Labels: difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted
- Requirements: FR-04
- Blocked by: ZKS-I040
- Likely files: `docs/FIXTURES.md`, `docs/HARNESS.md`

Describe each field with a complete example and the validation rules.

What to do:

1. Add `docs/FIXTURES.md` using a real generated example.

Acceptance criteria:

- [ ] Example parses with the loader (add a docs test)
- [ ] Linked from HARNESS.md

### ZKS-I042: Make binding checks consult the declared public-input schema

- Labels: difficulty: Medium, Priority: P1, enhancement, area: pool
- Requirements: FR-02, FR-16
- Blocked by: none
- Likely files: `crates/checks/src/pool.rs`, `crates/core/src/config.rs`

The config parses `[[public_inputs]]` bindings but the pool checks assume a fixed order. Make the checks use the declared bindings and record an unsupported reason for bindings they cannot exercise.

What to do:

1. Pass the declared bindings into the pool check configuration.
2. Add a test where the schema omits recipient and expect a specific record.

Acceptance criteria:

- [ ] Reference pool results unchanged
- [ ] Schema without recipient yields an explicit finding or unsupported record

### ZKS-I043: Write docs/CONFIG.md describing every configuration key

- Labels: difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted
- Requirements: FR-02
- Blocked by: ZKS-I036, ZKS-I039
- Likely files: `docs/CONFIG.md`, `crates/core/tests/docs.rs`

Document each key, default, bound and error with examples. Wait for the target and fixture sections to land so the page is accurate.

What to do:

1. List keys from `crates/core/src/config.rs`.
2. Add a docs test that the example config in the page parses.

Acceptance criteria:

- [ ] Every key documented
- [ ] Example config parses in a test

## M4 Wasm targets

### ZKS-I044: Document the Wasm toolchain setup

- Labels: difficulty: Easy, Priority: P1, documentation, reproducibility, area: soroban, good first issue, help-wanted
- Requirements: FR-19
- Blocked by: none
- Likely files: `docs/HARNESS.md`, `docs/WASM.md`

No Wasm build was possible in the original environment. Document how to install the `wasm32v1-none` target and the Stellar CLI, with versions.

What to do:

1. Write steps for rustup and the Stellar CLI.
2. State exact tool versions verified.

Acceptance criteria:

- [ ] Steps work on a clean machine (say which)
- [ ] Linked from docs/HARNESS.md

### ZKS-I045: Add scripts/build_wasm.sh for the reference and corpus contracts

- Labels: difficulty: Medium, Priority: P1, feature, area: soroban
- Requirements: FR-19
- Blocked by: ZKS-I044
- Likely files: `scripts/build_wasm.sh`

Build the reference verifier, reference pool and corpus contracts to Wasm reproducibly.

What to do:

1. Script must be idempotent and print tool versions.
2. Output goes to `target/wasm/`.

Acceptance criteria:

- [ ] Script produces .wasm files
- [ ] Running twice gives byte-identical output (or the difference is documented)

### ZKS-I046: Create SorobanContractTarget from Wasm bytes

- Labels: difficulty: Medium, Priority: P1, feature, area: soroban, area: checks
- Requirements: FR-19, FR-20
- Blocked by: ZKS-I045
- Likely files: `crates/checks/src/target.rs`

Allow targets to register a contract from Wasm bytes. Keep the native constructor.

What to do:

1. Add a second constructor taking Wasm bytes and constructor arguments.
2. Reject empty or oversize input with a typed error.

Acceptance criteria:

- [ ] The reference verifier campaign runs on Wasm
- [ ] Native path unchanged

### ZKS-I047: Test that native and Wasm runs give the same findings

- Labels: difficulty: Medium, Priority: P1, testing, regression, area: soroban, security: false-positive
- Requirements: FR-19
- Blocked by: ZKS-I046
- Likely files: `crates/checks/tests/`

Run the verifier campaign on both builds of the reference verifier and a few corpus verifiers and compare rule IDs.

What to do:

1. Add a test that skips with a clear message when Wasm files are missing.

Acceptance criteria:

- [ ] Findings match for the chosen cases
- [ ] Any difference is documented as an issue

### ZKS-I048: Create SorobanPoolTarget from Wasm bytes

- Labels: difficulty: Medium, Priority: P1, feature, area: soroban, area: pool
- Requirements: FR-19
- Blocked by: ZKS-I046
- Likely files: `crates/checks/src/soroban_pool.rs`

Same as the verifier issue, for the pool and its payout hook.

What to do:

1. Add a Wasm constructor path; keep the native one.

Acceptance criteria:

- [ ] Pool checks run on Wasm builds of the reference pool
- [ ] Native path unchanged

### ZKS-I049: Verify panic versus host-trap classification on Wasm

- Labels: difficulty: Medium, Priority: P1, testing, regression, area: soroban, security: false-positive
- Requirements: FR-05
- Blocked by: ZKS-I046
- Likely files: `crates/checks/src/target.rs`, `crates/checks/tests/`

Native mode needed diagnostic events and panic messages to tell a Rust panic from a host trap. Wasm traps surface differently (`WasmVm` errors).

What to do:

1. Write tests with a contract that panics and one that triggers a host crypto error, built to Wasm.
2. Adjust `classify_error` only if tests show misclassification.

Acceptance criteria:

- [ ] Both cases classified correctly on Wasm
- [ ] No change to native classification

### ZKS-I050: Measure budgets on Wasm and update the caveat

- Labels: difficulty: Medium, Priority: P1, feature, benchmark, area: soroban
- Requirements: FR-19, FR-20
- Blocked by: ZKS-I046, ZKS-I048
- Likely files: `crates/checks/src/budget.rs`

Native measurements omit VM costs. With Wasm targets, report Wasm figures and adjust the caveat text accordingly.

What to do:

1. Add a mode flag to the budget checks.
2. Update `MEASUREMENT_CAVEAT` only when Wasm is used.

Acceptance criteria:

- [ ] Wasm figures exceed native for the same operation (record both)
- [ ] Caveat text matches the mode

### ZKS-I051: Record native versus Wasm resource numbers in the docs

- Labels: difficulty: Easy, Priority: P2, benchmark, documentation
- Requirements: FR-19
- Blocked by: ZKS-I050
- Likely files: `docs/BENCHMARKS.md`

Publish the measured numbers with method, machine and versions.

What to do:

1. Add a table to `docs/STATUS.md` or a new `docs/BENCHMARKS.md`.

Acceptance criteria:

- [ ] Numbers reproducible with a documented command

### ZKS-I052: Run the corpus summary against Wasm builds

- Labels: difficulty: Hard, Priority: P2, testing, area: corpus, area: soroban
- Requirements: FR-26
- Blocked by: ZKS-I048, ZKS-I047
- Likely files: `corpus/src/runner.rs`, `corpus/tests/summary.rs`

Check that all 20 vulnerable cases are still detected and fixed variants stay clean when contracts run as Wasm.

What to do:

1. Add a Wasm mode to the corpus runner.
2. Document any case that behaves differently.

Acceptance criteria:

- [ ] Summary passes in both modes or differences are filed as issues

### ZKS-I053: CLI: build the verifier target from the configuration and a Wasm file

- Labels: difficulty: Hard, Priority: P1, feature, area: cli, area: verifier
- Requirements: FR-29, FR-04
- Blocked by: ZKS-I035, ZKS-I046, ZKS-I040
- Likely files: `crates/cli/src/lib.rs`, `crates/cli/tests/cli.rs`

Let `zk-sentinel check` run the verifier campaign on a user's Wasm contract using the config and a fixture file.

What to do:

1. Add flags for the fixture and wasm path overrides.
2. Return exit code 2 with a clear message for missing files.
3. Add an end-to-end test using the reference verifier Wasm.

Acceptance criteria:

- [ ] Campaign runs without writing Rust
- [ ] Errors are located and typed

### ZKS-I054: CLI: build the pool target from the configuration and a Wasm file

- Labels: difficulty: Hard, Priority: P1, feature, area: cli, area: pool
- Requirements: FR-29
- Blocked by: ZKS-I036, ZKS-I048, ZKS-I053
- Likely files: `crates/cli/src/lib.rs`

Same for pool checks, including the optional payout failure hook.

What to do:

1. Build the proof factory from the fixture's circuit description or reject clearly if absent.

Acceptance criteria:

- [ ] Pool checks run from the CLI on the reference pool Wasm

### ZKS-I055: CLI: replace the 'runtime campaigns skipped' record when a target is given

- Labels: difficulty: Easy, Priority: P1, enhancement, area: cli, area: reporting
- Requirements: FR-25
- Blocked by: ZKS-I053
- Likely files: `crates/cli/src/lib.rs`, `crates/cli/tests/cli.rs`

The report always lists runtime campaigns as skipped. When a target runs, the record must say what ran.

What to do:

1. Only add the skipped record when no runtime target was used.

Acceptance criteria:

- [ ] Reports with a runtime target contain no skipped runtime-campaigns record
- [ ] Reports without one still do

## M5 UltraHonk backend

### ZKS-I056: Research: UltraHonk verifier source, tag, license and tool versions

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

Read yugocabrio/rs-soroban-ultrahonk at a pinned tag and the Noir and bb versions it targets; record the license.

What to do:

1. Pin a tag or commit.
2. List the Noir, nargo and bb versions it expects.
3. Record the license and whether it can be a dev-dependency.
4. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

### ZKS-I057: Research: UltraHonk proof layout and sizes

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I056
- Likely files: `docs/RESEARCH_LEDGER.md`

Document the exact proof byte layout, field and curve, and fixed or variable sizes.

What to do:

1. Cite files and line ranges from the pinned tag.
2. Mark each fact High, Medium or Low confidence.
3. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

### ZKS-I058: Research: UltraHonk public-input order and canonical encoding

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I056
- Likely files: `docs/RESEARCH_LEDGER.md`

Document how public inputs are ordered and encoded, and what the verifier does with non-canonical values.

What to do:

1. Cite source and tests.
2. Note the scalar field modulus.
3. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

### ZKS-I059: Research: UltraHonk verification key layout and canonical form

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I056
- Likely files: `docs/RESEARCH_LEDGER.md`

Document the verifying key layout and define a canonical byte form for fingerprinting.

What to do:

1. Propose a fingerprint domain tag in the style of the Groth16 one.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

### ZKS-I060: Research: protocol host functions and cost of UltraHonk verification

- Labels: difficulty: Medium, Priority: P2, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I056
- Likely files: `docs/RESEARCH_LEDGER.md`

List the host functions used and the protocol version needed; note budget implications.

What to do:

1. Cite CAPs or implementation; do not estimate costs without measuring.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

### ZKS-I061: Research: reproducible generation of UltraHonk test proofs

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I056
- Likely files: `docs/RESEARCH_LEDGER.md`

Find pinned nargo and bb versions and commands that produce a small deterministic test proof, or identify a public upstream vector with its license.

What to do:

1. Record commands, versions and hashes of outputs.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

### ZKS-I062: Create the adapters/ultrahonk crate skeleton

- Labels: difficulty: Easy, Priority: P2, feature, area: verifier, good first issue
- Requirements: FR-03
- Blocked by: ZKS-I056
- Likely files: `adapters/ultrahonk/`, `Cargo.toml`

Add an empty adapter crate wired into the workspace whose capabilities are all reported as unsupported.

What to do:

1. Add the crate and register it in the workspace.
2. Implement `ProofAdapter` returning explicit unsupported results.
3. Add one test asserting that nothing is silently skipped.

Acceptance criteria:

- [ ] Workspace builds
- [ ] All mutation kinds are returned as unsupported

### ZKS-I063: UltraHonk: proof layout and encoding validation

- Labels: difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography
- Requirements: FR-03, FR-05
- Blocked by: ZKS-I057, ZKS-I062
- Likely files: `adapters/ultrahonk/src/`

Implement the layout and strict validation using only facts recorded in the ledger.

What to do:

1. Add positive, negative, boundary and hostile-input tests.

Acceptance criteria:

- [ ] Real fixture validates
- [ ] Malformed inputs return errors, never panics

### ZKS-I064: UltraHonk: scalar modulus and public-input size

- Labels: difficulty: Easy, Priority: P2, feature, area: verifier, area: cryptography
- Requirements: FR-06
- Blocked by: ZKS-I058, ZKS-I062
- Likely files: `adapters/ultrahonk/src/`

Expose the modulus and element size so public-input mutations can run.

What to do:

1. Add known-answer tests for the modulus.

Acceptance criteria:

- [ ] Modulus matches the research ledger
- [ ] Planners produce boundary mutations

### ZKS-I065: UltraHonk: supported mutations and the explicit unsupported list

- Labels: difficulty: Medium, Priority: P2, feature, area: verifier, area: fuzzing
- Requirements: FR-05
- Blocked by: ZKS-I063
- Likely files: `adapters/ultrahonk/src/`

Support mutations that are meaningful for the format (bit flips, truncation, extension) and return the rest as unsupported with reasons.

What to do:

1. Do not apply a generic byte mutation where the format makes it meaningless.

Acceptance criteria:

- [ ] Each unsupported kind has a reason
- [ ] Determinism test passes

### ZKS-I066: UltraHonk: key parsing and fingerprint

- Labels: difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography
- Requirements: FR-15
- Blocked by: ZKS-I059, ZKS-I062
- Likely files: `adapters/ultrahonk/src/`

Parse the key strictly and implement the fingerprint from the research.

What to do:

1. Add known-answer tests for the fingerprint.

Acceptance criteria:

- [ ] Fingerprint is deterministic
- [ ] Malformed keys return errors

### ZKS-I067: UltraHonk: reproducible fixture generation script

- Labels: difficulty: Hard, Priority: P2, reproducibility, area: verifier
- Requirements: FR-04
- Blocked by: ZKS-I061, ZKS-I062
- Likely files: `scripts/`, `adapters/ultrahonk/`

Add a script that generates the valid proof and key with pinned tool versions and prints their hashes.

What to do:

1. Script must fail loudly if tool versions differ.

Acceptance criteria:

- [ ] Two runs give identical hashes (or differences are explained)

### ZKS-I068: UltraHonk: commit the fixture with provenance metadata

- Labels: difficulty: Medium, Priority: P2, testing, area: verifier
- Requirements: FR-04
- Blocked by: ZKS-I067
- Likely files: `adapters/ultrahonk/tests/data/`

Store the fixture as data with tool versions, circuit hash and license.

What to do:

1. Add a loader test that checks the metadata fields.

Acceptance criteria:

- [ ] Fixture and metadata committed
- [ ] No secrets

### ZKS-I069: UltraHonk: register the upstream verifier in the test environment

- Labels: difficulty: Hard, Priority: P2, feature, area: soroban, area: verifier
- Requirements: FR-04
- Blocked by: ZKS-I060, ZKS-I068
- Likely files: `adapters/ultrahonk/`, `crates/checks/`

Use the upstream verifier as a dev-dependency (license permitting) and expose it as a target.

What to do:

1. Pin the exact version in `Cargo.lock`.

Acceptance criteria:

- [ ] Target built in tests
- [ ] License recorded

### ZKS-I070: UltraHonk: valid-proof baseline through Soroban

- Labels: difficulty: Medium, Priority: P2, testing, area: verifier, area: soroban
- Requirements: FR-04
- Blocked by: ZKS-I069, ZKS-I063
- Likely files: `adapters/ultrahonk/tests/`

Assert the valid fixture is accepted through real Soroban invocation before any mutation.

What to do:

1. A reject-all stub must fail this test.

Acceptance criteria:

- [ ] Valid proof accepted
- [ ] Rejecting target produces only a baseline finding

### ZKS-I071: UltraHonk: mutation campaign sanity test

- Labels: difficulty: Medium, Priority: P2, testing, area: verifier, area: fuzzing
- Requirements: FR-05, FR-06
- Blocked by: ZKS-I070, ZKS-I065
- Likely files: `adapters/ultrahonk/tests/`

Run the campaign against the upstream verifier and assert it reports no findings, and that an accept-all stub is detected.

What to do:

1. Record any unsupported mutation kinds in the output.

Acceptance criteria:

- [ ] No findings on the real verifier
- [ ] Accept-all stub detected

### ZKS-I072: CLI: select the UltraHonk adapter from the configuration

- Labels: difficulty: Easy, Priority: P2, feature, area: cli
- Requirements: FR-29
- Blocked by: ZKS-I063
- Likely files: `crates/cli/src/lib.rs`, `crates/cli/tests/cli.rs`

Remove the 'no adapter' unsupported record for `backend = "ultrahonk"` where the adapter now exists.

What to do:

1. Update the CLI adapter selection and its tests.

Acceptance criteria:

- [ ] ultrahonk config runs the available checks
- [ ] Missing features stay reported as unsupported

## M6 RISC Zero backend

### ZKS-I073: Research: RISC Zero Groth16 verifier source, tag and license

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

Read NethermindEth/stellar-risc0-verifier at a pinned tag; record license and compatibility.

What to do:

1. Pin a tag or commit.
2. Record the license.
3. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

### ZKS-I074: Research: RISC Zero seal, journal and image ID formats

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I073
- Likely files: `docs/RESEARCH_LEDGER.md`

Document encodings, sizes and canonical forms.

What to do:

1. Cite files and tests.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

### ZKS-I075: Research: claim digest, control root and public inputs

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I073
- Likely files: `docs/RESEARCH_LEDGER.md`

Document how the claim and control values become public inputs.

What to do:

1. Cite source; mark confidence.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

### ZKS-I076: Research: reproducible generation of RISC Zero test receipts

- Labels: difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted
- Requirements: FR-03
- Blocked by: ZKS-I073
- Likely files: `docs/RESEARCH_LEDGER.md`

Find pinned tool versions and commands for a small deterministic receipt, or a licensed public vector.

What to do:

1. Record versions and output hashes.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

Acceptance criteria:

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

### ZKS-I077: Create the adapters/risc0-groth16 crate skeleton

- Labels: difficulty: Easy, Priority: P2, feature, area: verifier, good first issue
- Requirements: FR-03
- Blocked by: ZKS-I073
- Likely files: `adapters/risc0-groth16/`, `Cargo.toml`

Empty adapter crate returning explicit unsupported results.

What to do:

1. Same pattern as the UltraHonk skeleton.

Acceptance criteria:

- [ ] Workspace builds
- [ ] Nothing skipped silently

### ZKS-I078: RISC Zero: seal layout and encoding validation

- Labels: difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography
- Requirements: FR-03, FR-05
- Blocked by: ZKS-I074, ZKS-I077
- Likely files: `adapters/risc0-groth16/src/`

Implement strict validation from ledger facts; reuse BN254 helpers where encodings match.

What to do:

1. Positive, negative, boundary and hostile-input tests.

Acceptance criteria:

- [ ] Real receipt validates
- [ ] Malformed input returns errors

### ZKS-I079: RISC Zero: public inputs (claim) encoding and size

- Labels: difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography
- Requirements: FR-06
- Blocked by: ZKS-I075, ZKS-I077
- Likely files: `adapters/risc0-groth16/src/`

Expose the input encoding and modulus so input mutations can run.

What to do:

1. Known-answer tests.

Acceptance criteria:

- [ ] Matches the ledger
- [ ] Planners produce mutations

### ZKS-I080: RISC Zero: supported mutations and the explicit unsupported list

- Labels: difficulty: Medium, Priority: P2, feature, area: verifier, area: fuzzing
- Requirements: FR-05
- Blocked by: ZKS-I078
- Likely files: `adapters/risc0-groth16/src/`

Only meaningful mutations; everything else unsupported with a reason.

What to do:

1. Determinism test.

Acceptance criteria:

- [ ] Each unsupported kind has a reason

### ZKS-I081: RISC Zero: reproducible fixture and provenance

- Labels: difficulty: Hard, Priority: P2, reproducibility, area: verifier
- Requirements: FR-04
- Blocked by: ZKS-I076, ZKS-I077
- Likely files: `scripts/`, `adapters/risc0-groth16/tests/data/`

Generate or import a valid receipt with pinned versions; commit it as data with provenance and license.

What to do:

1. Script fails if versions differ.

Acceptance criteria:

- [ ] Fixture and metadata committed

### ZKS-I082: RISC Zero: register the upstream verifier in the test environment

- Labels: difficulty: Hard, Priority: P2, feature, area: soroban, area: verifier
- Requirements: FR-04
- Blocked by: ZKS-I073, ZKS-I081
- Likely files: `adapters/risc0-groth16/`, `crates/checks/`

Use the upstream verifier as a dev-dependency and expose it as a target.

What to do:

1. Pin the exact version.

Acceptance criteria:

- [ ] Target works in tests
- [ ] License recorded

### ZKS-I083: RISC Zero: valid-receipt baseline through Soroban

- Labels: difficulty: Medium, Priority: P2, testing, area: verifier, area: soroban
- Requirements: FR-04
- Blocked by: ZKS-I082, ZKS-I078
- Likely files: `adapters/risc0-groth16/tests/`

Assert acceptance of the valid receipt before any mutation.

What to do:

1. A reject-all stub must fail this test.

Acceptance criteria:

- [ ] Valid receipt accepted

### ZKS-I084: RISC Zero: mutation campaign sanity test

- Labels: difficulty: Medium, Priority: P2, testing, area: verifier, area: fuzzing
- Requirements: FR-05, FR-06
- Blocked by: ZKS-I083, ZKS-I080, ZKS-I079
- Likely files: `adapters/risc0-groth16/tests/`

No findings on the real verifier; accept-all stub detected.

What to do:

1. Record unsupported kinds.

Acceptance criteria:

- [ ] Expected results

### ZKS-I085: CLI: select the RISC Zero adapter from the configuration

- Labels: difficulty: Easy, Priority: P2, feature, area: cli
- Requirements: FR-29
- Blocked by: ZKS-I078
- Likely files: `crates/cli/src/lib.rs`, `crates/cli/tests/cli.rs`

Remove the 'no adapter' record for `risc0-groth16` where the adapter now exists.

What to do:

1. Update selection and tests.

Acceptance criteria:

- [ ] Config runs available checks

## M7 Conformance and coverage

### ZKS-I086: Extract a reusable verifier conformance function

- Labels: difficulty: Medium, Priority: P1, refactor, testing, area: checks
- Requirements: FR-03
- Blocked by: none
- Likely files: `crates/checks/`

The Groth16 campaign tests check properties any backend should satisfy. Extract them into one function taking an adapter, a target and a fixture.

What to do:

1. Create the function in `crates/checks/tests/support/` or a public `conformance` module.
2. Keep all existing tests passing and unchanged in meaning.

Acceptance criteria:

- [ ] Groth16 tests call the shared function
- [ ] No test is weakened

### ZKS-I087: Run the conformance function for Groth16

- Labels: difficulty: Easy, Priority: P1, testing, area: groth16, good first issue
- Requirements: FR-03
- Blocked by: ZKS-I086
- Likely files: `crates/checks/tests/`

Wire Groth16 into the shared function.

What to do:

1. One test per property, named after the property.

Acceptance criteria:

- [ ] All properties pass

### ZKS-I088: Conformance: assert that unsupported checks are reported, never hidden

- Labels: difficulty: Easy, Priority: P1, testing, area: checks, security: false-negative, good first issue
- Requirements: FR-03, FR-25
- Blocked by: ZKS-I086
- Likely files: `crates/checks/tests/`

Add a conformance property: an adapter that cannot support a check must yield an unsupported record.

What to do:

1. Use a stub adapter with no scalar modulus.

Acceptance criteria:

- [ ] Property passes for Groth16 and the stub

### ZKS-I089: Conformance: UltraHonk

- Labels: difficulty: Easy, Priority: P2, testing, area: verifier
- Requirements: FR-03
- Blocked by: ZKS-I086, ZKS-I071
- Likely files: `crates/checks/tests/`

Plug the UltraHonk adapter into the suite.

What to do:

1. One line of wiring plus any documented exceptions.

Acceptance criteria:

- [ ] Suite passes

### ZKS-I090: Conformance: RISC Zero

- Labels: difficulty: Easy, Priority: P2, testing, area: verifier
- Requirements: FR-03
- Blocked by: ZKS-I086, ZKS-I084
- Likely files: `crates/checks/tests/`

Plug the RISC Zero adapter into the suite.

What to do:

1. Wiring plus documented exceptions.

Acceptance criteria:

- [ ] Suite passes

### ZKS-I091: Document and script line-coverage measurement

- Labels: difficulty: Medium, Priority: P2, coverage, reproducibility, area: ci
- Requirements: NFR-11
- Blocked by: ZKS-I013
- Likely files: `scripts/coverage.sh`, `CONTRIBUTING.md`

Add instructions and a script using `cargo-llvm-cov` (or equivalent) so coverage is measured the same way by everyone.

What to do:

1. Pin the tool version.
2. Do not add a coverage badge.

Acceptance criteria:

- [ ] Script prints per-crate coverage
- [ ] Documented in CONTRIBUTING.md

### ZKS-I092: Record the baseline coverage per crate

- Labels: difficulty: Easy, Priority: P2, coverage, documentation
- Requirements: NFR-11
- Blocked by: ZKS-I091
- Likely files: `docs/STATUS.md`

Publish the first numbers with method and date.

What to do:

1. Add a table to `docs/STATUS.md`.

Acceptance criteria:

- [ ] Numbers reproducible with the script

### ZKS-I093: Add tests for the least-covered paths in the lint crate

- Labels: difficulty: Medium, Priority: P2, coverage, testing, area: static-analysis
- Requirements: FR-22
- Blocked by: ZKS-I092
- Likely files: `crates/lint/tests/`

Find uncovered branches in `crates/lint` and add tests; no production changes except bug fixes found by the new tests.

What to do:

1. List uncovered lines in the PR.

Acceptance criteria:

- [ ] Coverage increases
- [ ] Every new test asserts behaviour

### ZKS-I094: Add tests for the least-covered paths in the checks crate

- Labels: difficulty: Medium, Priority: P2, coverage, testing, area: checks
- Requirements: FR-05
- Blocked by: ZKS-I092
- Likely files: `crates/checks/tests/`

Same for `crates/checks`.

What to do:

1. List uncovered lines in the PR.

Acceptance criteria:

- [ ] Coverage increases

## M8 Check gaps

### ZKS-I095: Toy prover: circuit shape with chain and contract identifier inputs

- Labels: difficulty: Medium, Priority: P1, feature, area: groth16, area: cryptography
- Requirements: FR-16
- Blocked by: none
- Likely files: `adapters/groth16-bn254/src/prover.rs`, `adapters/groth16-bn254/tests/adapter.rs`

Add a circuit shape whose public inputs include a chain id and a contract id, bound by constraints, for testing replay across contexts.

What to do:

1. Extend `CircuitShape` without changing existing shapes.
2. Add valid-proof and verification tests.

Acceptance criteria:

- [ ] Existing shapes and tests unchanged
- [ ] New shape verifies natively

### ZKS-I096: ProofFactory carries chain and contract context

- Labels: difficulty: Medium, Priority: P1, refactor, area: pool
- Requirements: FR-16
- Blocked by: ZKS-I095
- Likely files: `crates/checks/src/pool.rs`, `corpus/src/factory.rs`

Extend the factory interface so proofs can be generated for a chosen chain and contract id, with defaults that keep existing behaviour.

What to do:

1. Add an optional context parameter or a builder; update callers mechanically.

Acceptance criteria:

- [ ] All existing tests pass unchanged
- [ ] New context path tested

### ZKS-I097: Check chain identifier binding

- Labels: difficulty: Medium, Priority: P1, feature, area: pool, security: false-negative
- Requirements: FR-16
- Blocked by: ZKS-I096, ZKS-I042
- Likely files: `crates/checks/src/pool.rs`, `crates/checks/tests/pool.rs`

Replay a valid withdrawal under a different chain id and require rejection. Record unsupported when the schema declares no chain id.

What to do:

1. Replace the unsupported record with a real check when the schema declares `chain_id`.

Acceptance criteria:

- [ ] Rejected on the reference pool
- [ ] Detected on a flawed fake
- [ ] Unsupported record remains when undeclared

### ZKS-I098: Check contract identifier binding

- Labels: difficulty: Medium, Priority: P1, feature, area: pool, security: false-negative
- Requirements: FR-16
- Blocked by: ZKS-I096, ZKS-I042
- Likely files: `crates/checks/src/pool.rs`, `crates/checks/tests/pool.rs`

Same for the contract id.

What to do:

1. Mirror the chain-id check.

Acceptance criteria:

- [ ] Same acceptance as the chain-id check

### ZKS-I099: Corpus case: pool ignores the chain identifier

- Labels: difficulty: Medium, Priority: P2, feature, area: corpus
- Requirements: FR-26
- Blocked by: ZKS-I097
- Likely files: `corpus/`

Add case ZKS-C021 with exploit and kit tests and a fixed variant.

What to do:

1. Follow the corpus contribution steps in CONTRIBUTING.md.

Acceptance criteria:

- [ ] Exploit and kit tests pass
- [ ] Fixed variant has no findings

### ZKS-I100: Corpus case: pool ignores the contract identifier

- Labels: difficulty: Medium, Priority: P2, feature, area: corpus
- Requirements: FR-26
- Blocked by: ZKS-I098, ZKS-I099
- Likely files: `corpus/`

Add the next case after the chain-id one.

What to do:

1. Same steps.

Acceptance criteria:

- [ ] Exploit and kit tests pass

### ZKS-I101: Write the pool conservation model

- Labels: difficulty: Easy, Priority: P2, research, documentation, area: pool
- Requirements: FR-14
- Blocked by: none
- Likely files: `docs/ACCOUNTING.md`

Define precisely what 'total out never exceeds total in' means for the toy pool and which operations are in scope.

What to do:

1. Write `docs/ACCOUNTING.md` with the model and its limits.

Acceptance criteria:

- [ ] Model reviewed by a maintainer

### ZKS-I102: Randomized accounting property test

- Labels: difficulty: Hard, Priority: P2, testing, area: pool, security: false-negative
- Requirements: FR-14
- Blocked by: ZKS-I101
- Likely files: `crates/checks/tests/`, `reference/`

Seeded, bounded random sequences of deposits and withdrawals against the reference pool, asserting conservation.

What to do:

1. Record the seed in every failure message.
2. Bound sequence length.

Acceptance criteria:

- [ ] Passes on the reference pool
- [ ] Seed reproduces a failure

### ZKS-I103: Corpus case: pool can pay out more than was deposited

- Labels: difficulty: Medium, Priority: P3, feature, area: corpus
- Requirements: FR-26, FR-14
- Blocked by: ZKS-I102
- Likely files: `corpus/`

Add a flawed pool that violates conservation, detected by the accounting test.

What to do:

1. Add exploit and kit tests.

Acceptance criteria:

- [ ] Detected on vulnerable, clean on fixed

### ZKS-I104: Research: patterns for upgrade and key-rotation guardrails

- Labels: difficulty: Easy, Priority: P2, research, area: static-analysis, security: threat-model
- Requirements: FR-17
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

List common guardrail patterns in Soroban contracts (timelock, multisig, two-step transfer) and how a syntactic lint could recognise them.

What to do:

1. Cite real contracts or docs; no code changes.

Acceptance criteria:

- [ ] Pattern list with sources and known false-positive risks

### ZKS-I105: Lint: report upgrade and key-change paths without guardrails

- Labels: difficulty: Medium, Priority: P2, feature, area: static-analysis
- Requirements: FR-17, FR-22
- Blocked by: ZKS-I104
- Likely files: `crates/lint/`, `crates/core/src/checklist.rs`

Implement the rule from the research as a low-confidence heuristic with a clear manual follow-up.

What to do:

1. Failing and passing samples; zero findings on the reference crate.

Acceptance criteria:

- [ ] Rule documented in the registry and checklist (CL-21)

### ZKS-I106: Research: what 'privacy mode' means per backend (FR-18)

- Labels: difficulty: Medium, Priority: P2, research, area: cryptography, security: threat-model
- Requirements: FR-18
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

FR-18 asks to warn when a verifier accepts a non-zero-knowledge mode where privacy is claimed. Define what that means for Groth16, UltraHonk and RISC Zero.

What to do:

1. Cite upstream docs; list what is detectable from contract code.

Acceptance criteria:

- [ ] Rule proposal or a documented decision that it is not detectable

### ZKS-I107: Corpus case or manual entry for a false privacy claim

- Labels: difficulty: Medium, Priority: P3, research, area: corpus, security: threat-model
- Requirements: FR-26, FR-18
- Blocked by: ZKS-I106
- Likely files: `corpus/`, `docs/`

Add a measurable example or document it as a manual-only checklist case.

What to do:

1. Follow the research outcome.

Acceptance criteria:

- [ ] Either a tested case or a documented manual item

## M9 Fuzzing

### ZKS-I108: Make the cargo-fuzz scaffold build against the reference verifier

- Labels: difficulty: Medium, Priority: P1, testing, area: fuzzing, help-wanted
- Requirements: FR-08
- Blocked by: none
- Likely files: `fuzz/`, `crates/cli/src/scaffold.rs`

`init --fuzz` output was only syntax-checked. On a machine with nightly and cargo-fuzz, make a tracked `fuzz/` example that builds against the reference verifier.

What to do:

1. Document the exact nightly version used.
2. Fix the template if it fails to compile and update its test.

Acceptance criteria:

- [ ] `cargo fuzz build` succeeds
- [ ] Template changes covered by the CLI scaffold test

### ZKS-I109: Run the fuzz target for 60 seconds and record the result

- Labels: difficulty: Easy, Priority: P1, testing, area: fuzzing, help-wanted, good first issue
- Requirements: FR-08
- Blocked by: ZKS-I108
- Likely files: `docs/STATUS.md`

FR-08 acceptance requires a run of 60 seconds. Run it and record command, machine and outcome.

What to do:

1. Run `cargo fuzz run verify_proof -- -max_total_time=60`.

Acceptance criteria:

- [ ] Result recorded in docs/STATUS.md

### ZKS-I110: Run a short fuzz job in scheduled CI

- Labels: difficulty: Medium, Priority: P2, feature, area: ci, area: fuzzing
- Requirements: FR-08
- Blocked by: ZKS-I109, ZKS-I013
- Likely files: `.github/workflows/`

Add a nightly scheduled job that runs the fuzz target for a bounded time.

What to do:

1. Use a time limit and a failure artifact of the crashing input only.

Acceptance criteria:

- [ ] Job runs on a schedule
- [ ] Crash input is uploaded when found

### ZKS-I111: Export accepted-mutation inputs of corpus cases as fuzz seeds

- Labels: difficulty: Medium, Priority: P2, feature, area: corpus, area: fuzzing
- Requirements: FR-09
- Blocked by: none
- Likely files: `corpus/`, `fuzz/`

Write the inputs that made vulnerable corpus variants accept a mutation into seed files.

What to do:

1. Add a test-only exporter; seeds go under `fuzz/corpus/` as data.

Acceptance criteria:

- [ ] Seeds are deterministic
- [ ] Files are small and text-only

### ZKS-I112: Replay a seed directory before random fuzzing

- Labels: difficulty: Medium, Priority: P2, feature, area: fuzzing
- Requirements: FR-09
- Blocked by: ZKS-I111
- Likely files: `crates/checks/src/fuzz.rs`, `crates/checks/tests/fuzz.rs`

Let `run_fuzz` replay provided seed inputs first, deterministically.

What to do:

1. Add a `seeds` option with bounds on count and size.

Acceptance criteria:

- [ ] A known-bad seed is found on iteration one

### ZKS-I113: Fuzz: use adapter point variants for structure-aware mutations

- Labels: difficulty: Medium, Priority: P2, enhancement, area: fuzzing, area: groth16
- Requirements: FR-08
- Blocked by: none
- Likely files: `crates/checks/src/fuzz.rs`

Derive some fuzz cases from the adapter's semantic variants (off-curve, subgroup) instead of random bytes only.

What to do:

1. Keep determinism and size bounds.

Acceptance criteria:

- [ ] Fuzz tests unchanged in meaning
- [ ] New cases appear in statistics

### ZKS-I114: Document the fuzzing workflow

- Labels: difficulty: Easy, Priority: P2, documentation, area: fuzzing, good first issue, help-wanted
- Requirements: FR-08
- Blocked by: ZKS-I109
- Likely files: `docs/FUZZING.md`, `docs/HARNESS.md`

Write `docs/FUZZING.md`: in-process fuzzing versus cargo-fuzz, bounds, reproducing a finding from its seed.

What to do:

1. Only document commands that were run.

Acceptance criteria:

- [ ] Page linked from HARNESS.md

## M10 Static analysis

### ZKS-I115: Lint: panic!, unreachable! and todo! reachable from entrypoints

- Labels: difficulty: Easy, Priority: P2, feature, area: static-analysis, good first issue, help-wanted
- Requirements: FR-22
- Blocked by: none
- Likely files: `crates/lint/src/analysis.rs`, `crates/lint/tests/rules.rs`

Extend the panic-on-input rule to explicit panic-like macros in contract entrypoints.

What to do:

1. Failing and passing samples.
2. Keep zero findings on the reference crate.

Acceptance criteria:

- [ ] Rule tested
- [ ] Documented in the checklist

### ZKS-I116: Lint: analyse expressions inside macro bodies

- Labels: difficulty: Medium, Priority: P2, enhancement, area: static-analysis, security: false-negative
- Requirements: FR-22
- Blocked by: none
- Likely files: `crates/lint/src/analysis.rs`

A dropped verify result inside a macro is not seen today.

What to do:

1. Parse macro token streams as expressions where possible.
2. Bound recursion.

Acceptance criteria:

- [ ] New failing sample flagged
- [ ] No false positives on the reference crate

### ZKS-I117: Lint: unbounded persistent storage growth

- Labels: difficulty: Medium, Priority: P2, feature, area: static-analysis
- Requirements: FR-21
- Blocked by: none
- Likely files: `crates/lint/`

Flag persistent writes of vectors or maps that grow per call without a bound.

What to do:

1. Failing and passing samples.

Acceptance criteria:

- [ ] Reference crate clean

### ZKS-I118: Lint: persistent writes without extend_ttl

- Labels: difficulty: Medium, Priority: P2, feature, area: static-analysis
- Requirements: FR-21
- Blocked by: none
- Likely files: `crates/lint/`

Flag persistent entries written without TTL handling.

What to do:

1. Failing and passing samples.

Acceptance criteria:

- [ ] Reference crate clean

### ZKS-I119: Lint: require_auth on an argument instead of the stored admin

- Labels: difficulty: Medium, Priority: P2, feature, area: static-analysis, security: false-negative
- Requirements: FR-22
- Blocked by: none
- Likely files: `crates/lint/`

A function that calls `require_auth` on a caller-supplied address without comparing it to the stored admin does not protect anything.

What to do:

1. Failing and passing samples including the reference pool's deposit.

Acceptance criteria:

- [ ] No new findings on the reference crate

### ZKS-I120: Run the lint on open-source Soroban contracts and record false positives

- Labels: difficulty: Medium, Priority: P1, research, testing, area: static-analysis, security: false-positive, help-wanted
- Requirements: FR-22, NFR-02
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

NFR-02 asks for few false positives on clean contracts. Run the lint on at least three licensed open-source Soroban contracts and classify each finding.

What to do:

1. Record repo, commit and license for every contract.
2. Classify each finding as true positive, false positive or unclear.

Acceptance criteria:

- [ ] Results table committed in docs
- [ ] False positives become issues

### ZKS-I121: Lint: exact line and column tests for every rule

- Labels: difficulty: Easy, Priority: P3, testing, area: static-analysis, good first issue, help-wanted
- Requirements: FR-22
- Blocked by: none
- Likely files: `crates/lint/tests/rules.rs`

Assert exact locations so SARIF locations stay trustworthy.

What to do:

1. Add one test per rule.

Acceptance criteria:

- [ ] Every rule asserts line and column

### ZKS-I122: Document each lint rule with a failing and a passing example

- Labels: difficulty: Easy, Priority: P2, documentation, area: static-analysis, good first issue, help-wanted
- Requirements: FR-22
- Blocked by: ZKS-I024
- Likely files: `docs/rules/`, `crates/lint/tests/`

Write `docs/rules/` pages generated or copied from tested samples.

What to do:

1. Add a docs test that each example behaves as documented.

Acceptance criteria:

- [ ] One page per lint rule

## M11 Keys and budgets

### ZKS-I123: Freeze the Groth16 key fingerprint with known-answer tests

- Labels: difficulty: Easy, Priority: P1, testing, reproducibility, area: groth16, good first issue, help-wanted
- Requirements: FR-15
- Blocked by: none
- Likely files: `adapters/groth16-bn254/tests/adapter.rs`

Any change to the fingerprint algorithm silently breaks existing deployments. Add fixed input/output vectors.

What to do:

1. Add at least three vectors including the toy key.

Acceptance criteria:

- [ ] Test fails when the algorithm changes

### ZKS-I124: Document the canonical key representation and fingerprint

- Labels: difficulty: Easy, Priority: P2, documentation, area: groth16, good first issue, help-wanted
- Requirements: FR-15
- Blocked by: none
- Likely files: `docs/FINGERPRINT.md`

Write the algorithm, domain tag and canonical form in `docs/FINGERPRINT.md`.

What to do:

1. Include the toy key vector.

Acceptance criteria:

- [ ] Linked from ARCHITECTURE.md

### ZKS-I125: Check the key's input count against the configured public inputs

- Labels: difficulty: Easy, Priority: P2, enhancement, area: groth16, good first issue
- Requirements: FR-15, FR-02
- Blocked by: ZKS-I042
- Likely files: `crates/checks/src/keys.rs`

If the config declares N public inputs and the key has a different number, report it.

What to do:

1. Add a finding or unsupported record with both numbers.

Acceptance criteria:

- [ ] Mismatch detected
- [ ] Match is silent

### ZKS-I126: Detect degenerate Groth16 keys

- Labels: difficulty: Medium, Priority: P2, feature, area: groth16, security: soundness
- Requirements: FR-15
- Blocked by: none
- Likely files: `adapters/groth16-bn254/src/proof.rs`, `crates/checks/src/keys.rs`

Flag keys where alpha or beta is infinity, or gamma equals delta, as static warnings.

What to do:

1. Failing and passing tests with edited toy keys.

Acceptance criteria:

- [ ] Findings have location-free evidence and fix hints

### ZKS-I127: Research: obtain a circom key with an unused public input

- Labels: difficulty: Medium, Priority: P2, research, area: groth16
- Requirements: FR-22, FR-26
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

arkworks cannot produce an infinity IC point. Find a reproducible circom or snarkjs path that does, with licenses.

What to do:

1. Document tool versions and commands.

Acceptance criteria:

- [ ] Ledger entry with a reproducible recipe

### ZKS-I128: Commit the circom key fixture with provenance

- Labels: difficulty: Medium, Priority: P2, testing, area: groth16
- Requirements: FR-22
- Blocked by: ZKS-I127
- Likely files: `adapters/groth16-bn254/tests/data/`

Store the key as data and test that the unconstrained input is detected.

What to do:

1. Add a provenance README next to the data.

Acceptance criteria:

- [ ] Detected by `check_verifying_key`

### ZKS-I129: Corpus case: key with an unconstrained public input

- Labels: difficulty: Medium, Priority: P2, feature, area: corpus, security: false-negative
- Requirements: FR-26, FR-22
- Blocked by: ZKS-I128
- Likely files: `corpus/`

Add the case with a demonstration that a proof stays valid when the input changes.

What to do:

1. Exploit test without the kit.

Acceptance criteria:

- [ ] Detected on vulnerable, clean on fixed

### ZKS-I130: Generate worst-case budget fixtures

- Labels: difficulty: Medium, Priority: P2, feature, area: checks
- Requirements: FR-19
- Blocked by: none
- Likely files: `crates/checks/src/budget.rs`

Provide fixtures with maximum public inputs and maximum-magnitude scalars for budget runs.

What to do:

1. Use the toy prover shapes.

Acceptance criteria:

- [ ] Budget check accepts a list of named cases

### ZKS-I131: Corpus case: cost grows with attacker input

- Labels: difficulty: Medium, Priority: P2, feature, area: corpus
- Requirements: FR-26, FR-20
- Blocked by: ZKS-I130
- Likely files: `corpus/`

Add a verifier whose cost grows with unbounded inputs and an exploit exceeding a configured limit.

What to do:

1. Exploit and kit tests.

Acceptance criteria:

- [ ] ZKS-BUDGET-EXCEEDED detected on vulnerable, clean on fixed

### ZKS-I132: Benchmark the mutation campaign runtime

- Labels: difficulty: Medium, Priority: P3, benchmark, area: checks
- Requirements: NFR-03
- Blocked by: none
- Likely files: `docs/BENCHMARKS.md`

Measure campaign runtime for the reference verifier with fixed seeds and record the method.

What to do:

1. Use `std::time::Instant` in a test or example; no new dependency.

Acceptance criteria:

- [ ] Numbers and machine recorded in docs/BENCHMARKS.md

### ZKS-I133: Reduce the corpus summary runtime without changing results

- Labels: difficulty: Medium, Priority: P3, performance, area: corpus
- Requirements: NFR-03
- Blocked by: none
- Likely files: `corpus/src/runner.rs`

The summary takes about a minute in debug builds. Share expensive setup between runs without changing any result.

What to do:

1. Profile first and post the profile.
2. Keep every corpus test unchanged.

Acceptance criteria:

- [ ] Runtime reduced
- [ ] All 20 cases produce identical findings

## M12 Corpus

### ZKS-I134: Research: public fixed ZK bugs that map to Soroban verifier or pool logic

- Labels: difficulty: Medium, Priority: P2, research, area: corpus, security: threat-model, help-wanted
- Requirements: FR-27
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

Survey public, already-fixed bugs (for example zksecurity/zkbugs, 0xPARC/zk-bug-tracker) and list those reproducible as contract-side cases.

What to do:

1. Record source, commit, license and fix status for each candidate.

Acceptance criteria:

- [ ] Candidate list with licenses
- [ ] No unfixed vulnerabilities included

### ZKS-I135: Corpus: template and checklist for adding a real fixed-bug case

- Labels: difficulty: Easy, Priority: P3, documentation, area: corpus, good first issue, help-wanted
- Requirements: FR-27
- Blocked by: ZKS-I134
- Likely files: `CONTRIBUTING.md`, `docs/`

Write the steps and required metadata (source, commit, license, permission) for real cases.

What to do:

1. Extend `CONTRIBUTING.md` corpus section.

Acceptance criteria:

- [ ] Checklist includes license and disclosure checks

### ZKS-I136: Generate a documentation page per corpus case

- Labels: difficulty: Easy, Priority: P2, documentation, area: corpus, good first issue, help-wanted
- Requirements: FR-27
- Blocked by: none
- Likely files: `docs/corpus/`, `scripts/`

Render `corpus/cases.json` into `docs/corpus/<id>.md` and test that they are in sync.

What to do:

1. Add a small renderer script and a sync test.

Acceptance criteria:

- [ ] 20 pages generated
- [ ] Test fails when stale

### ZKS-I137: Report taxonomy classes without a corpus case

- Labels: difficulty: Easy, Priority: P3, testing, area: corpus, good first issue
- Requirements: FR-26
- Blocked by: none
- Likely files: `corpus/src/summary.rs`, `corpus/tests/summary.rs`

Today `resource_exhaustion` and `false_privacy_claim` have no case. Make the summary print uncovered classes.

What to do:

1. Add to the summary Markdown and test it.

Acceptance criteria:

- [ ] Uncovered classes listed

## M13 Documentation

### ZKS-I138: Tutorial: Groth16 from install to first report

- Labels: difficulty: Medium, Priority: P1, documentation, area: cli
- Requirements: FR-32
- Blocked by: none
- Likely files: `docs/tutorials/groth16.md`

Walk through install, init, checking the sample repository, reading the report and running the corpus.

What to do:

1. Run every command on a clean checkout and paste real output.

Acceptance criteria:

- [ ] Commands verified (say on which OS)
- [ ] Linked from README

### ZKS-I139: Tutorial: write a pool harness for your own contract

- Labels: difficulty: Medium, Priority: P2, documentation, area: pool
- Requirements: FR-32
- Blocked by: ZKS-I036
- Likely files: `docs/tutorials/pool.md`, `crates/checks/examples/`

Show how to implement a `PoolTarget` and `ProofFactory`, or use the config-based path.

What to do:

1. Use the corpus pool as the worked example; the example must compile.

Acceptance criteria:

- [ ] Example compiles in CI

### ZKS-I140: Tutorial: add a corpus case

- Labels: difficulty: Easy, Priority: P3, documentation, area: corpus, good first issue, help-wanted
- Requirements: FR-32
- Blocked by: none
- Likely files: `docs/tutorials/corpus-case.md`

Step-by-step walkthrough of the exploit test, kit test and metadata entry.

What to do:

1. Use an existing case as the example.

Acceptance criteria:

- [ ] Steps match the repository

### ZKS-I141: Requirement traceability table (FR to code to tests)

- Labels: difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: none
- Likely files: `docs/TRACEABILITY.md`, `crates/core/tests/docs.rs`

For each of the 32 requirements, link the code and the tests that cover it.

What to do:

1. Generate by hand; add a docs test that every path in the table exists.

Acceptance criteria:

- [ ] 32 rows
- [ ] Links valid

### ZKS-I142: Write docs/THREAT_MODEL.md from the project context

- Labels: difficulty: Medium, Priority: P2, documentation, security: threat-model
- Requirements: NFR-11
- Blocked by: none
- Likely files: `docs/THREAT_MODEL.md`

Describe attackers, assets, trust boundaries and what is out of scope, using the twelve-class taxonomy.

What to do:

1. Cite PROJECT_CONTEXT.md; add nothing the tool does not address.

Acceptance criteria:

- [ ] Each class links to rules and checklist items

### ZKS-I143: Consolidate 'what this tool cannot see' in one page

- Labels: difficulty: Easy, Priority: P2, documentation, security: threat-model, good first issue, help-wanted
- Requirements: NFR-13
- Blocked by: none
- Likely files: `docs/LIMITATIONS.md`, `README.md`

Gather every limitation now spread over STATUS, HARNESS and the checks.

What to do:

1. Link each item to the issue that would address it.

Acceptance criteria:

- [ ] Page linked from README

### ZKS-I144: FAQ: why checks are skipped or unsupported, and what native means

- Labels: difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted
- Requirements: NFR-11
- Blocked by: none
- Likely files: `docs/FAQ.md`

Answer the questions new users will have.

What to do:

1. Keep answers short and link to detail.

Acceptance criteria:

- [ ] At least ten questions

### ZKS-I145: Documentation: using SARIF output in GitHub Actions

- Labels: difficulty: Easy, Priority: P2, documentation, area: ci
- Requirements: FR-30
- Blocked by: ZKS-I027
- Likely files: `docs/CI.md`

Write a verified workflow snippet that uploads the report.

What to do:

1. Test the snippet in a scratch repository.

Acceptance criteria:

- [ ] Snippet verified

## M14 Release readiness

### ZKS-I146: Provide a GitHub Action wrapper

- Labels: difficulty: Medium, Priority: P2, feature, area: ci, area: cli
- Requirements: FR-30
- Blocked by: ZKS-I013, ZKS-I027
- Likely files: `action.yml`, `docs/CI.md`

Wrap `zk-sentinel check` as a composite action with pinned versions and SARIF upload.

What to do:

1. Least-privilege permissions; no secrets.

Acceptance criteria:

- [ ] Example workflow uses the action

### ZKS-I147: Research: current mainnet protocol and ZK host-function status

- Labels: difficulty: Easy, Priority: P1, research, area: soroban, security: threat-model, good first issue, help-wanted
- Requirements: NFR-06
- Blocked by: none
- Likely files: `docs/RESEARCH_LEDGER.md`

Verify the live protocol and whether CAP-74, CAP-75 and CAP-80 semantics changed after Protocol 26. The Protocol 28 outcome was never verified.

What to do:

1. Cite official sources with dates.

Acceptance criteria:

- [ ] Ledger entry with sources

### ZKS-I148: Update report assumptions after the protocol check

- Labels: difficulty: Easy, Priority: P2, documentation, area: reporting
- Requirements: NFR-06
- Blocked by: ZKS-I147
- Likely files: `crates/cli/src/lib.rs`, `docs/`

Update the host-function assumption text printed in reports and in docs.

What to do:

1. Keep wording factual and dated.

Acceptance criteria:

- [ ] Text matches the ledger

### ZKS-I149: Write docs/RELEASING.md

- Labels: difficulty: Easy, Priority: P2, documentation
- Requirements: NFR-10
- Blocked by: ZKS-I002, ZKS-I013, ZKS-I005
- Likely files: `docs/RELEASING.md`

List what must be true before tagging v0.1.0: license, CI green, audit clean, Wasm budgets, SARIF verified, two backends, tutorial timed.

What to do:

1. Link each item to its issue.

Acceptance criteria:

- [ ] Checklist references real issues
