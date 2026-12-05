# Issue backlog

Small, independently reviewable tasks for the remaining work. This file is generated from `docs/issues/backlog.json`; edit the JSON and regenerate (`python3 scripts/render_backlog.py`). Use `scripts/create_issues.sh` (or `docs/AGENT_ISSUE_PROMPT.md`) to open them on GitHub.

Requirement IDs refer to `docs/PROJECT_CONTEXT.md`.

## M1 Backends

### ZKS-I01: Research: UltraHonk verifier on Soroban (formats, versions, license)

- Labels: research, backend:ultrahonk
- Requirements: FR-03
- Difficulty: research
- Likely files: `docs/RESEARCH_LEDGER.md`

Read the exact tag of yugocabrio/rs-soroban-ultrahonk and the Noir/bb version it targets. Record proof layout, verification key layout, public-input encoding and order, field and curve, transcript hash, canonical encodings, error behaviour, protocol host functions needed, and the license. Do not guess: cite tags, commits and files.

Acceptance criteria:

- [ ] A new section in docs/RESEARCH_LEDGER.md with source URL, tag or commit, access date, claim and confidence for every fact
- [ ] A list of open questions that block an adapter
- [ ] No code changes

### ZKS-I02: Implement the UltraHonk proof adapter (parse, validate, layout)

- Labels: backend:ultrahonk, good-first-after-research
- Requirements: FR-03, FR-05
- Difficulty: intermediate
- Depends on: ZKS-I01
- Likely files: `adapters/ultrahonk/`

Implement ProofAdapter for UltraHonk in a new adapters/ultrahonk crate: proof layout, strict encoding validation, scalar modulus, public-input size, and an explicit unsupported list for point mutations that are not meaningful.

Acceptance criteria:

- [ ] Adapter passes its own parse and round-trip tests with a real fixture
- [ ] Mutations that are not meaningful are returned by unsupported_mutations, never silently skipped
- [ ] cargo fmt, clippy -D warnings and tests pass

### ZKS-I03: UltraHonk fixture generation and valid-proof baseline

- Labels: backend:ultrahonk, testing
- Requirements: FR-04
- Difficulty: intermediate
- Depends on: ZKS-I02
- Likely files: `adapters/ultrahonk/tests/`, `docs/RESEARCH_LEDGER.md`

Produce a known-valid UltraHonk proof and key for a small circuit with pinned nargo and bb versions, or reuse a public upstream vector with its license recorded. Store as data with provenance metadata and verify it through the Soroban test environment.

Acceptance criteria:

- [ ] Fixture and metadata (tool versions, circuit hash) committed as data
- [ ] A test asserts the valid proof is accepted through Soroban invocation before any mutation

### ZKS-I04: Research: RISC Zero Groth16 verifier on Soroban

- Labels: research, backend:risc0
- Requirements: FR-03
- Difficulty: research
- Likely files: `docs/RESEARCH_LEDGER.md`

Read NethermindEth/stellar-risc0-verifier at a pinned tag: seal, journal and image ID formats, claim digest and control root handling, public inputs, canonical encodings, and which host functions and protocol version it needs. Record license and compatibility with the repository.

Acceptance criteria:

- [ ] New section in docs/RESEARCH_LEDGER.md with pinned tag and cited files
- [ ] Open questions listed
- [ ] No code changes

### ZKS-I05: Implement the RISC Zero Groth16 adapter

- Labels: backend:risc0
- Requirements: FR-03, FR-05
- Difficulty: intermediate
- Depends on: ZKS-I04
- Likely files: `adapters/risc0-groth16/`

Implement ProofAdapter for RISC Zero Groth16 seals in adapters/risc0-groth16 using the formats from the research issue. Reuse the BN254 encoding helpers from adapters/groth16-bn254 where the encodings match, and say so in comments only if the repository allows comments.

Acceptance criteria:

- [ ] Parse, validate and round-trip tests with a real receipt
- [ ] Unsupported mutations are explicit
- [ ] Clippy and tests pass

### ZKS-I06: Adapter conformance suite run against every backend

- Labels: testing, backend:all
- Requirements: FR-03
- Difficulty: intermediate
- Likely files: `crates/checks/tests/`, `adapters/`

Extract the checks in crates/checks/tests into a reusable conformance function that takes an adapter, a target and a fixture, and run it for each implemented backend so that the same suite runs against all reference verifiers.

Acceptance criteria:

- [ ] A single test body parameterised over adapters
- [ ] Groth16 passes today; new adapters plug in by adding one line
- [ ] Unsupported checks are asserted, not hidden

### ZKS-I07: Use the declared public-input schema in the pool and binding checks

- Labels: enhancement, config
- Requirements: FR-02, FR-16
- Difficulty: good first issue
- Likely files: `crates/checks/src/pool.rs`, `crates/core/src/config.rs`

The configuration parses [[public_inputs]] names and bindings but the pool checks assume the order root, nullifier, recipient, amount through the proof factory. Make the binding checks consult the declared schema and report a clear unsupported record when a declared binding (chain_id, contract_id) cannot be exercised.

Acceptance criteria:

- [ ] A test where the schema omits recipient yields an explicit finding or unsupported record
- [ ] No behaviour change for the reference pool

## M2 Wasm targets

### ZKS-I08: Install the wasm32v1-none target and build the reference contracts to Wasm

- Labels: infrastructure
- Requirements: FR-19, FR-20
- Difficulty: intermediate
- Likely files: `scripts/build_wasm.sh`, `docs/HARNESS.md`

Document and script building reference/ and corpus/ contracts to Wasm with the Stellar CLI or cargo build for wasm32v1-none. The development container used so far had no rustup and could not do this.

Acceptance criteria:

- [ ] scripts/build_wasm.sh produces .wasm files
- [ ] The script is idempotent and documented in docs/HARNESS.md

### ZKS-I09: Register Wasm contracts in SorobanContractTarget and SorobanPoolTarget

- Labels: enhancement
- Requirements: FR-19, FR-20
- Difficulty: intermediate
- Depends on: ZKS-I08
- Likely files: `crates/checks/src/target.rs`, `crates/checks/src/soroban_pool.rs`

Allow targets to be created from Wasm bytes (env.register with the wasm) so budget numbers include Wasm VM costs. Keep the native path.

Acceptance criteria:

- [ ] A test runs the verifier campaign against the Wasm build of the reference verifier
- [ ] Budget statistics differ from the native run and the caveat text is updated accordingly

### ZKS-I10: CLI runtime mode for user contracts (target description file)

- Labels: enhancement, cli
- Requirements: FR-29, FR-04
- Difficulty: intermediate
- Depends on: ZKS-I09
- Likely files: `crates/cli/src/lib.rs`, `crates/core/src/config.rs`

Add a target section to the configuration (wasm path, verifier function name, pool function names, recipient encoding) and let `zk-sentinel check` build the runtime targets from it, so runtime campaigns work without writing Rust.

Acceptance criteria:

- [ ] check --config runs the verifier campaign and pool checks on a Wasm build
- [ ] Invalid target descriptions produce file:line:column errors
- [ ] docs/HARNESS.md updated

### ZKS-I11: Make the recipient and amount encodings configurable

- Labels: enhancement, config
- Requirements: FR-16
- Difficulty: good first issue
- Likely files: `crates/checks/src/soroban_pool.rs`

The Soroban pool target assumes recipient = sha256(xdr(address)) with the top three bits cleared and amount as a big-endian u128. Make both encodings configurable (with those as defaults) and test with a second encoding.

Acceptance criteria:

- [ ] Two encodings tested
- [ ] Defaults unchanged

## M3 Fuzzing

### ZKS-I12: Run the generated cargo-fuzz harness for 60 seconds (nightly)

- Labels: fuzzing, infrastructure
- Requirements: FR-08
- Difficulty: intermediate
- Likely files: `crates/cli/src/scaffold.rs`, `docs/HARNESS.md`

On a machine with rustup, nightly and cargo-fuzz, make `zk-sentinel init --fuzz` output build against the reference verifier and run for 60 seconds. The generated scaffold was only syntax-checked so far.

Acceptance criteria:

- [ ] A documented command sequence that builds and runs the target for 60 seconds
- [ ] Any template fixes committed with a test that parses the new template

### ZKS-I13: Seed the fuzz corpus from known-bad corpus inputs and replay them first

- Labels: fuzzing
- Requirements: FR-09
- Difficulty: intermediate
- Likely files: `crates/checks/src/fuzz.rs`, `corpus/`

Export the accepted-mutation inputs of the corpus cases as fuzz seed files and make run_fuzz replay a provided seed directory before random inputs.

Acceptance criteria:

- [ ] Seeds are replayed first, deterministically
- [ ] A test shows a seeded known-bad input is found on iteration one

### ZKS-I14: Add a property test for total payouts never exceeding total deposits

- Labels: testing
- Requirements: FR-14
- Difficulty: intermediate
- Likely files: `crates/checks/`, `corpus/src/pool.rs`

Add a seeded randomized sequence of deposits and withdrawals against the reference pool and assert conservation. Needs a pool target that tracks deposit amounts; extend the corpus pool or the reference pool in a separate commit.

Acceptance criteria:

- [ ] Seeded and bounded
- [ ] A flawed variant in the corpus fails the property

## M4 Check gaps

### ZKS-I15: Check chain and contract identifier binding

- Labels: enhancement
- Requirements: FR-16
- Difficulty: intermediate
- Likely files: `adapters/groth16-bn254/src/prover.rs`, `crates/checks/src/pool.rs`, `corpus/`

Add a circuit shape with a chain id and a contract id public input to the toy prover, a proof factory that binds them, and replace the unsupported record for chain-contract-binding with a real check that replays a proof under another chain or contract id.

Acceptance criteria:

- [ ] Corpus case and exploit test for a pool that ignores the chain id
- [ ] The check passes on the fixed pool and is no longer unsupported

### ZKS-I16: Lint: detect upgrade and key-rotation paths and missing guardrails

- Labels: lint
- Requirements: FR-17, FR-22
- Difficulty: intermediate
- Likely files: `crates/lint/`, `crates/core/src/checklist.rs`

Add a rule that reports upgrade or key-change entrypoints that lack a delay, multisig or timelock pattern, as a heuristic suspicion with low confidence and a clear manual follow-up. Define the patterns in the issue discussion first.

Acceptance criteria:

- [ ] Failing and passing samples
- [ ] Documented limitations
- [ ] Checklist item CL-21 updated to cite the rule

### ZKS-I17: Research and define the privacy-mode warning rule

- Labels: research, lint
- Requirements: FR-18
- Difficulty: research
- Likely files: `docs/RESEARCH_LEDGER.md`

FR-18 asks to warn when a verifier accepts proofs of a non-zero-knowledge mode where privacy is claimed. Research what that means for each backend (for example Noir/UltraHonk ZK versus non-ZK flavours, RISC Zero receipts) and write the detection rule proposal.

Acceptance criteria:

- [ ] Rule proposal with sources
- [ ] No code changes

### ZKS-I18: Lint: flag unbounded persistent storage growth and missing TTL handling

- Labels: lint
- Requirements: FR-21
- Difficulty: intermediate
- Likely files: `crates/lint/`

Report persistent-storage writes of vectors or maps that grow per call without a bound, and persistent entries written without extend_ttl.

Acceptance criteria:

- [ ] Failing and passing samples
- [ ] Zero findings on the reference crate

### ZKS-I19: Lint: also analyse expressions inside macro bodies

- Labels: lint, enhancement
- Requirements: FR-22
- Difficulty: intermediate
- Likely files: `crates/lint/src/analysis.rs`

A dropped verify result inside a macro (for example vec![client.verify(..)]) is not seen. Parse macro token streams as expressions where possible.

Acceptance criteria:

- [ ] A failing sample now flagged
- [ ] No new false positives on the reference crate

### ZKS-I20: Lint: report panic!, unreachable! and todo! reachable from entrypoints

- Labels: lint, good first issue
- Requirements: FR-22
- Difficulty: good first issue
- Likely files: `crates/lint/src/analysis.rs`

Extend the panic-on-input rule to explicit panic-like macros in contract entrypoints, with the same taint approach and a clear low-confidence label.

Acceptance criteria:

- [ ] Failing and passing samples
- [ ] Documented in the checklist

### ZKS-I21: Verifying-key analysis for circom-style keys with infinity IC points

- Labels: corpus, testing
- Requirements: FR-22, FR-26
- Difficulty: intermediate
- Likely files: `corpus/`, `adapters/groth16-bn254/`

arkworks adds input-consistency constraints, so its keys never contain an infinity IC point. Obtain or generate a circom key where a public input is unused, add a fixture and a corpus case for ZKS-VK-UNCONSTRAINED-INPUT with an exploit demonstration.

Acceptance criteria:

- [ ] Fixture with provenance
- [ ] Corpus case with exploit and kit tests

## M5 CI and developer experience

### ZKS-I22: Add the GitHub Actions workflow (fmt, clippy, test, audit)

- Labels: ci
- Requirements: FR-30
- Difficulty: good first issue
- Likely files: `.github/workflows/ci.yml`

Add .github/workflows/ci.yml running cargo fmt --check, clippy -D warnings, cargo test --workspace --all-features and cargo audit. Add README badges only after the workflow has passed on main.

Acceptance criteria:

- [ ] Workflow passes on a fresh clone
- [ ] No badge until it has passed

### ZKS-I23: Run cargo audit and cargo deny and record the results

- Labels: security, infrastructure
- Requirements: NFR-09
- Difficulty: good first issue
- Likely files: `deny.toml`, `docs/STATUS.md`

cargo-audit could not be installed in the original development container. Run it (and optionally cargo-deny), commit a deny.toml if used, and document any accepted advisories.

Acceptance criteria:

- [ ] Command output recorded in docs/STATUS.md
- [ ] Dependencies pinned by Cargo.lock

### ZKS-I24: Verify SARIF upload in GitHub code scanning

- Labels: ci, sarif
- Requirements: FR-24
- Difficulty: intermediate
- Likely files: `crates/core/src/sarif.rs`

Upload the output of `zk-sentinel check --format sarif` using github/codeql-action/upload-sarif on a test repository and fix anything GitHub rejects (for example result locations, rule metadata or size limits).

Acceptance criteria:

- [ ] A passing upload with screenshots or logs linked in the PR
- [ ] Schema tests updated for any fix

### ZKS-I25: GitHub Action and pre-commit hook

- Labels: ci, cli
- Requirements: FR-30
- Difficulty: intermediate
- Depends on: ZKS-I22
- Likely files: `action.yml`, `.pre-commit-hooks.yaml`

Provide an action (composite or Docker) and a pre-commit hook that run `zk-sentinel check --fail-on high`. The action must fail a pull request that introduces a known-bad pattern from the corpus.

Acceptance criteria:

- [ ] Example workflow using the action
- [ ] A test pull request that fails
- [ ] Hook documented

### ZKS-I26: Tutorial: Groth16/BN254 from install to first report

- Labels: docs
- Requirements: FR-32
- Difficulty: good first issue
- Likely files: `docs/tutorials/groth16.md`

Write docs/tutorials/groth16.md: install, init, check the sample repository, read the report, run the corpus, write a harness for your own verifier. Every command must be copy-paste tested.

Acceptance criteria:

- [ ] Commands verified on a clean machine
- [ ] Links to the checklist and corpus

### ZKS-I27: Publish the findings schema as a JSON Schema file

- Labels: docs, schema
- Requirements: FR-24, FR-31
- Difficulty: good first issue
- Likely files: `schema/`, `crates/core/tests/`

Generate and publish schema/report-1.0.0.json for the findings report and validate sample reports against it in a test.

Acceptance criteria:

- [ ] Schema file committed
- [ ] Test validates a real report and rejects a broken one

### ZKS-I28: Make `check` runnable from the example directory with its own config

- Labels: cli, docs
- Requirements: FR-29
- Difficulty: good first issue
- Likely files: `crates/cli/tests/cli.rs`, `docs/STATUS.md`

Document and test running the CLI from examples/sample-registry so the bundled zk-sentinel.toml is used, and measure and record the time from clone to first report.

Acceptance criteria:

- [ ] Measured timings recorded in docs/STATUS.md
- [ ] A test for the auto-detected config

## M6 Corpus expansion

### ZKS-I29: Corpus case for resource exhaustion (worst-case verification)

- Labels: corpus
- Requirements: FR-26, FR-20
- Difficulty: intermediate
- Likely files: `corpus/`

Add a verifier or pool whose cost grows with attacker input (for example unbounded public inputs) and an exploit that exceeds the configured budget. The kit must report ZKS-BUDGET-EXCEEDED on the vulnerable variant and nothing on the fixed one.

Acceptance criteria:

- [ ] Exploit and kit tests
- [ ] Case added to cases.json with all required fields

### ZKS-I30: Corpus case for a false privacy claim

- Labels: corpus, research
- Requirements: FR-26, FR-18
- Difficulty: research
- Likely files: `corpus/`, `docs/`

Define a measurable example (for example an amount or timing that links deposits and withdrawals) and a detection or manual-checklist path for it. If it is not detectable, add it as a documented manual case.

Acceptance criteria:

- [ ] Documented decision
- [ ] If detectable: exploit and kit tests

### ZKS-I31: Add already-public, fixed real-world bugs as corpus cases (with permission)

- Labels: corpus, research
- Requirements: FR-27
- Difficulty: intermediate
- Likely files: `corpus/`

Review public fixed ZK bugs (for example from zksecurity/zkbugs and 0xPARC/zk-bug-tracker) and reproduce those that map to Soroban verifier or pool logic. Record source, commit and license. Do not publish anything unfixed or without the maintainers' permission.

Acceptance criteria:

- [ ] At most one case per PR
- [ ] Source and commit recorded in cases.json
- [ ] License of the source checked

### ZKS-I32: Strengthen the corpus summary into a CI regression gate

- Labels: ci, corpus
- Requirements: FR-26
- Difficulty: good first issue
- Depends on: ZKS-I22
- Likely files: `.github/workflows/`, `corpus/tests/summary.rs`

Add a CI job that runs the corpus summary and fails if any vulnerable variant is missed or any fixed variant has findings, keeping the self-authored notice in the output.

Acceptance criteria:

- [ ] CI job added
- [ ] The self-authored notice stays in the artifact

## M7 Release readiness

### ZKS-I33: Owner decision: choose and add a license

- Labels: governance, owner
- Requirements: NFR-10
- Difficulty: owner decision
- Likely files: `LICENSE`, `README.md`, `CONTRIBUTING.md`, `crates/core/tests/data/`

The license is undecided. Review Apache-2.0 versus MIT, dependency compatibility (arkworks is MIT/Apache, soroban-sdk is Apache-2.0) and the vendored SARIF schema test file, then add the LICENSE file and update README and CONTRIBUTING. Do this before accepting outside contributions.

Acceptance criteria:

- [ ] LICENSE added
- [ ] README and CONTRIBUTING updated
- [ ] Vendored test data redistribution terms confirmed or replaced

### ZKS-I34: Check repository, crate and CLI name availability

- Labels: governance
- Requirements: NFR-10
- Difficulty: good first issue

Check GitHub slug, crates.io names (soroban-zk-sentinel-*), the zk-sentinel binary name and trademark/domain concerns. Report findings; do not rename anything without a separate plan.

Acceptance criteria:

- [ ] Written report in the issue
- [ ] No code changes

### ZKS-I35: Resolve the Protocol 28 and later ZK host-function status

- Labels: research
- Requirements: NFR-06
- Difficulty: research
- Likely files: `docs/RESEARCH_LEDGER.md`, `crates/cli/src/lib.rs`

Verify which protocol is live on mainnet and testnet and whether CAP-74, CAP-75 and CAP-80 semantics changed. Update the assumptions printed in reports and docs/RESEARCH_LEDGER.md.

Acceptance criteria:

- [ ] Ledger entry with sources and dates
- [ ] Report assumption text updated if needed

### ZKS-I36: Responsible-disclosure contact and private vulnerability reporting

- Labels: governance, security
- Requirements: NFR-11
- Difficulty: owner decision
- Likely files: `SECURITY.md`

Enable GitHub private vulnerability reporting (or add a monitored address) and complete the contact section of SECURITY.md.

Acceptance criteria:

- [ ] SECURITY.md has a working contact
- [ ] Reporting path tested
