#!/usr/bin/env bash
# Creates one GitHub issue per backlog entry using the GitHub CLI.
# Usage: REPO=owner/name ./scripts/create_issues.sh        (dry run by default)
#        REPO=owner/name DRY_RUN=0 ./scripts/create_issues.sh
set -euo pipefail
: "${REPO:?set REPO=owner/name}"
DRY_RUN="${DRY_RUN:-1}"
if [ "$DRY_RUN" = "0" ]; then gh auth status >/dev/null; fi

ensure_milestone() {
  if [ "$DRY_RUN" = "0" ]; then gh api -X POST "repos/$REPO/milestones" -f title="$1" >/dev/null 2>&1 || true; fi
}

ensure_label() {
  if [ "$DRY_RUN" = "0" ]; then gh label create "$1" --repo "$REPO" --force >/dev/null 2>&1 || true; fi
}

create() {
  local title="$1" labels="$2" milestone="$3" body="$4"
  if [ "$DRY_RUN" = "1" ]; then
    printf "DRY RUN: %s [labels: %s] [milestone: %s]\n" "$title" "$labels" "$milestone"
    return
  fi
  IFS="," read -ra L <<< "$labels"
  local args=()
  for l in "${L[@]}"; do ensure_label "$l"; args+=(--label "$l"); done
  ensure_milestone "$milestone"
  if existing=$(gh issue list --repo "$REPO" --state all --search "in:title \"$title\"" --json title --jq ".[].title" | grep -Fx -- "$title"); then
    echo "exists, skipping: $title"; return
  fi
  gh issue create --repo "$REPO" --title "$title" --body "$body" --milestone "$milestone" "${args[@]}"
}

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I01  
**Milestone:** M1 Backends  
**Requirements:** FR-03  
**Difficulty:** research

Read the exact tag of yugocabrio/rs-soroban-ultrahonk and the Noir/bb version it targets. Record proof layout, verification key layout, public-input encoding and order, field and curve, transcript hash, canonical encodings, error behaviour, protocol host functions needed, and the license. Do not guess: cite tags, commits and files.

## Acceptance criteria

- [ ] A new section in docs/RESEARCH_LEDGER.md with source URL, tag or commit, access date, claim and confidence for every fact
- [ ] A list of open questions that block an adapter
- [ ] No code changes

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I01] Research: UltraHonk verifier on Soroban (formats, versions, license)' research,backend:ultrahonk 'M1 Backends' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I02  
**Milestone:** M1 Backends  
**Requirements:** FR-03, FR-05  
**Difficulty:** intermediate
**Depends on:** ZKS-I01 (open it first)

Implement ProofAdapter for UltraHonk in a new adapters/ultrahonk crate: proof layout, strict encoding validation, scalar modulus, public-input size, and an explicit unsupported list for point mutations that are not meaningful.

## Acceptance criteria

- [ ] Adapter passes its own parse and round-trip tests with a real fixture
- [ ] Mutations that are not meaningful are returned by unsupported_mutations, never silently skipped
- [ ] cargo fmt, clippy -D warnings and tests pass

## Likely files

- `adapters/ultrahonk/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I02] Implement the UltraHonk proof adapter (parse, validate, layout)' backend:ultrahonk,good-first-after-research 'M1 Backends' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I03  
**Milestone:** M1 Backends  
**Requirements:** FR-04  
**Difficulty:** intermediate
**Depends on:** ZKS-I02 (open it first)

Produce a known-valid UltraHonk proof and key for a small circuit with pinned nargo and bb versions, or reuse a public upstream vector with its license recorded. Store as data with provenance metadata and verify it through the Soroban test environment.

## Acceptance criteria

- [ ] Fixture and metadata (tool versions, circuit hash) committed as data
- [ ] A test asserts the valid proof is accepted through Soroban invocation before any mutation

## Likely files

- `adapters/ultrahonk/tests/`
- `docs/RESEARCH_LEDGER.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I03] UltraHonk fixture generation and valid-proof baseline' backend:ultrahonk,testing 'M1 Backends' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I04  
**Milestone:** M1 Backends  
**Requirements:** FR-03  
**Difficulty:** research

Read NethermindEth/stellar-risc0-verifier at a pinned tag: seal, journal and image ID formats, claim digest and control root handling, public inputs, canonical encodings, and which host functions and protocol version it needs. Record license and compatibility with the repository.

## Acceptance criteria

- [ ] New section in docs/RESEARCH_LEDGER.md with pinned tag and cited files
- [ ] Open questions listed
- [ ] No code changes

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I04] Research: RISC Zero Groth16 verifier on Soroban' research,backend:risc0 'M1 Backends' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I05  
**Milestone:** M1 Backends  
**Requirements:** FR-03, FR-05  
**Difficulty:** intermediate
**Depends on:** ZKS-I04 (open it first)

Implement ProofAdapter for RISC Zero Groth16 seals in adapters/risc0-groth16 using the formats from the research issue. Reuse the BN254 encoding helpers from adapters/groth16-bn254 where the encodings match, and say so in comments only if the repository allows comments.

## Acceptance criteria

- [ ] Parse, validate and round-trip tests with a real receipt
- [ ] Unsupported mutations are explicit
- [ ] Clippy and tests pass

## Likely files

- `adapters/risc0-groth16/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I05] Implement the RISC Zero Groth16 adapter' backend:risc0 'M1 Backends' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I06  
**Milestone:** M1 Backends  
**Requirements:** FR-03  
**Difficulty:** intermediate

Extract the checks in crates/checks/tests into a reusable conformance function that takes an adapter, a target and a fixture, and run it for each implemented backend so that the same suite runs against all reference verifiers.

## Acceptance criteria

- [ ] A single test body parameterised over adapters
- [ ] Groth16 passes today; new adapters plug in by adding one line
- [ ] Unsupported checks are asserted, not hidden

## Likely files

- `crates/checks/tests/`
- `adapters/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I06] Adapter conformance suite run against every backend' testing,backend:all 'M1 Backends' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I07  
**Milestone:** M1 Backends  
**Requirements:** FR-02, FR-16  
**Difficulty:** good first issue

The configuration parses [[public_inputs]] names and bindings but the pool checks assume the order root, nullifier, recipient, amount through the proof factory. Make the binding checks consult the declared schema and report a clear unsupported record when a declared binding (chain_id, contract_id) cannot be exercised.

## Acceptance criteria

- [ ] A test where the schema omits recipient yields an explicit finding or unsupported record
- [ ] No behaviour change for the reference pool

## Likely files

- `crates/checks/src/pool.rs`
- `crates/core/src/config.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I07] Use the declared public-input schema in the pool and binding checks' 'enhancement,config,good first issue' 'M1 Backends' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I08  
**Milestone:** M2 Wasm targets  
**Requirements:** FR-19, FR-20  
**Difficulty:** intermediate

Document and script building reference/ and corpus/ contracts to Wasm with the Stellar CLI or cargo build for wasm32v1-none. The development container used so far had no rustup and could not do this.

## Acceptance criteria

- [ ] scripts/build_wasm.sh produces .wasm files
- [ ] The script is idempotent and documented in docs/HARNESS.md

## Likely files

- `scripts/build_wasm.sh`
- `docs/HARNESS.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I08] Install the wasm32v1-none target and build the reference contracts to Wasm' infrastructure 'M2 Wasm targets' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I09  
**Milestone:** M2 Wasm targets  
**Requirements:** FR-19, FR-20  
**Difficulty:** intermediate
**Depends on:** ZKS-I08 (open it first)

Allow targets to be created from Wasm bytes (env.register with the wasm) so budget numbers include Wasm VM costs. Keep the native path.

## Acceptance criteria

- [ ] A test runs the verifier campaign against the Wasm build of the reference verifier
- [ ] Budget statistics differ from the native run and the caveat text is updated accordingly

## Likely files

- `crates/checks/src/target.rs`
- `crates/checks/src/soroban_pool.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I09] Register Wasm contracts in SorobanContractTarget and SorobanPoolTarget' enhancement 'M2 Wasm targets' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I10  
**Milestone:** M2 Wasm targets  
**Requirements:** FR-29, FR-04  
**Difficulty:** intermediate
**Depends on:** ZKS-I09 (open it first)

Add a target section to the configuration (wasm path, verifier function name, pool function names, recipient encoding) and let `zk-sentinel check` build the runtime targets from it, so runtime campaigns work without writing Rust.

## Acceptance criteria

- [ ] check --config runs the verifier campaign and pool checks on a Wasm build
- [ ] Invalid target descriptions produce file:line:column errors
- [ ] docs/HARNESS.md updated

## Likely files

- `crates/cli/src/lib.rs`
- `crates/core/src/config.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I10] CLI runtime mode for user contracts (target description file)' enhancement,cli 'M2 Wasm targets' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I11  
**Milestone:** M2 Wasm targets  
**Requirements:** FR-16  
**Difficulty:** good first issue

The Soroban pool target assumes recipient = sha256(xdr(address)) with the top three bits cleared and amount as a big-endian u128. Make both encodings configurable (with those as defaults) and test with a second encoding.

## Acceptance criteria

- [ ] Two encodings tested
- [ ] Defaults unchanged

## Likely files

- `crates/checks/src/soroban_pool.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I11] Make the recipient and amount encodings configurable' 'enhancement,config,good first issue' 'M2 Wasm targets' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I12  
**Milestone:** M3 Fuzzing  
**Requirements:** FR-08  
**Difficulty:** intermediate

On a machine with rustup, nightly and cargo-fuzz, make `zk-sentinel init --fuzz` output build against the reference verifier and run for 60 seconds. The generated scaffold was only syntax-checked so far.

## Acceptance criteria

- [ ] A documented command sequence that builds and runs the target for 60 seconds
- [ ] Any template fixes committed with a test that parses the new template

## Likely files

- `crates/cli/src/scaffold.rs`
- `docs/HARNESS.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I12] Run the generated cargo-fuzz harness for 60 seconds (nightly)' fuzzing,infrastructure 'M3 Fuzzing' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I13  
**Milestone:** M3 Fuzzing  
**Requirements:** FR-09  
**Difficulty:** intermediate

Export the accepted-mutation inputs of the corpus cases as fuzz seed files and make run_fuzz replay a provided seed directory before random inputs.

## Acceptance criteria

- [ ] Seeds are replayed first, deterministically
- [ ] A test shows a seeded known-bad input is found on iteration one

## Likely files

- `crates/checks/src/fuzz.rs`
- `corpus/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I13] Seed the fuzz corpus from known-bad corpus inputs and replay them first' fuzzing 'M3 Fuzzing' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I14  
**Milestone:** M3 Fuzzing  
**Requirements:** FR-14  
**Difficulty:** intermediate

Add a seeded randomized sequence of deposits and withdrawals against the reference pool and assert conservation. Needs a pool target that tracks deposit amounts; extend the corpus pool or the reference pool in a separate commit.

## Acceptance criteria

- [ ] Seeded and bounded
- [ ] A flawed variant in the corpus fails the property

## Likely files

- `crates/checks/`
- `corpus/src/pool.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I14] Add a property test for total payouts never exceeding total deposits' testing 'M3 Fuzzing' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I15  
**Milestone:** M4 Check gaps  
**Requirements:** FR-16  
**Difficulty:** intermediate

Add a circuit shape with a chain id and a contract id public input to the toy prover, a proof factory that binds them, and replace the unsupported record for chain-contract-binding with a real check that replays a proof under another chain or contract id.

## Acceptance criteria

- [ ] Corpus case and exploit test for a pool that ignores the chain id
- [ ] The check passes on the fixed pool and is no longer unsupported

## Likely files

- `adapters/groth16-bn254/src/prover.rs`
- `crates/checks/src/pool.rs`
- `corpus/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I15] Check chain and contract identifier binding' enhancement 'M4 Check gaps' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I16  
**Milestone:** M4 Check gaps  
**Requirements:** FR-17, FR-22  
**Difficulty:** intermediate

Add a rule that reports upgrade or key-change entrypoints that lack a delay, multisig or timelock pattern, as a heuristic suspicion with low confidence and a clear manual follow-up. Define the patterns in the issue discussion first.

## Acceptance criteria

- [ ] Failing and passing samples
- [ ] Documented limitations
- [ ] Checklist item CL-21 updated to cite the rule

## Likely files

- `crates/lint/`
- `crates/core/src/checklist.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I16] Lint: detect upgrade and key-rotation paths and missing guardrails' lint 'M4 Check gaps' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I17  
**Milestone:** M4 Check gaps  
**Requirements:** FR-18  
**Difficulty:** research

FR-18 asks to warn when a verifier accepts proofs of a non-zero-knowledge mode where privacy is claimed. Research what that means for each backend (for example Noir/UltraHonk ZK versus non-ZK flavours, RISC Zero receipts) and write the detection rule proposal.

## Acceptance criteria

- [ ] Rule proposal with sources
- [ ] No code changes

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I17] Research and define the privacy-mode warning rule' research,lint 'M4 Check gaps' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I18  
**Milestone:** M4 Check gaps  
**Requirements:** FR-21  
**Difficulty:** intermediate

Report persistent-storage writes of vectors or maps that grow per call without a bound, and persistent entries written without extend_ttl.

## Acceptance criteria

- [ ] Failing and passing samples
- [ ] Zero findings on the reference crate

## Likely files

- `crates/lint/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I18] Lint: flag unbounded persistent storage growth and missing TTL handling' lint 'M4 Check gaps' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I19  
**Milestone:** M4 Check gaps  
**Requirements:** FR-22  
**Difficulty:** intermediate

A dropped verify result inside a macro (for example vec![client.verify(..)]) is not seen. Parse macro token streams as expressions where possible.

## Acceptance criteria

- [ ] A failing sample now flagged
- [ ] No new false positives on the reference crate

## Likely files

- `crates/lint/src/analysis.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I19] Lint: also analyse expressions inside macro bodies' lint,enhancement 'M4 Check gaps' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I20  
**Milestone:** M4 Check gaps  
**Requirements:** FR-22  
**Difficulty:** good first issue

Extend the panic-on-input rule to explicit panic-like macros in contract entrypoints, with the same taint approach and a clear low-confidence label.

## Acceptance criteria

- [ ] Failing and passing samples
- [ ] Documented in the checklist

## Likely files

- `crates/lint/src/analysis.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I20] Lint: report panic!, unreachable! and todo! reachable from entrypoints' 'lint,good first issue' 'M4 Check gaps' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I21  
**Milestone:** M4 Check gaps  
**Requirements:** FR-22, FR-26  
**Difficulty:** intermediate

arkworks adds input-consistency constraints, so its keys never contain an infinity IC point. Obtain or generate a circom key where a public input is unused, add a fixture and a corpus case for ZKS-VK-UNCONSTRAINED-INPUT with an exploit demonstration.

## Acceptance criteria

- [ ] Fixture with provenance
- [ ] Corpus case with exploit and kit tests

## Likely files

- `corpus/`
- `adapters/groth16-bn254/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I21] Verifying-key analysis for circom-style keys with infinity IC points' corpus,testing 'M4 Check gaps' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I22  
**Milestone:** M5 CI and developer experience  
**Requirements:** FR-30  
**Difficulty:** good first issue

Add .github/workflows/ci.yml running cargo fmt --check, clippy -D warnings, cargo test --workspace --all-features and cargo audit. Add README badges only after the workflow has passed on main.

## Acceptance criteria

- [ ] Workflow passes on a fresh clone
- [ ] No badge until it has passed

## Likely files

- `.github/workflows/ci.yml`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I22] Add the GitHub Actions workflow (fmt, clippy, test, audit)' 'ci,good first issue' 'M5 CI and developer experience' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I23  
**Milestone:** M5 CI and developer experience  
**Requirements:** NFR-09  
**Difficulty:** good first issue

cargo-audit could not be installed in the original development container. Run it (and optionally cargo-deny), commit a deny.toml if used, and document any accepted advisories.

## Acceptance criteria

- [ ] Command output recorded in docs/STATUS.md
- [ ] Dependencies pinned by Cargo.lock

## Likely files

- `deny.toml`
- `docs/STATUS.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I23] Run cargo audit and cargo deny and record the results' 'security,infrastructure,good first issue' 'M5 CI and developer experience' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I24  
**Milestone:** M5 CI and developer experience  
**Requirements:** FR-24  
**Difficulty:** intermediate

Upload the output of `zk-sentinel check --format sarif` using github/codeql-action/upload-sarif on a test repository and fix anything GitHub rejects (for example result locations, rule metadata or size limits).

## Acceptance criteria

- [ ] A passing upload with screenshots or logs linked in the PR
- [ ] Schema tests updated for any fix

## Likely files

- `crates/core/src/sarif.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I24] Verify SARIF upload in GitHub code scanning' ci,sarif 'M5 CI and developer experience' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I25  
**Milestone:** M5 CI and developer experience  
**Requirements:** FR-30  
**Difficulty:** intermediate
**Depends on:** ZKS-I22 (open it first)

Provide an action (composite or Docker) and a pre-commit hook that run `zk-sentinel check --fail-on high`. The action must fail a pull request that introduces a known-bad pattern from the corpus.

## Acceptance criteria

- [ ] Example workflow using the action
- [ ] A test pull request that fails
- [ ] Hook documented

## Likely files

- `action.yml`
- `.pre-commit-hooks.yaml`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I25] GitHub Action and pre-commit hook' ci,cli 'M5 CI and developer experience' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I26  
**Milestone:** M5 CI and developer experience  
**Requirements:** FR-32  
**Difficulty:** good first issue

Write docs/tutorials/groth16.md: install, init, check the sample repository, read the report, run the corpus, write a harness for your own verifier. Every command must be copy-paste tested.

## Acceptance criteria

- [ ] Commands verified on a clean machine
- [ ] Links to the checklist and corpus

## Likely files

- `docs/tutorials/groth16.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I26] Tutorial: Groth16/BN254 from install to first report' 'docs,good first issue' 'M5 CI and developer experience' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I27  
**Milestone:** M5 CI and developer experience  
**Requirements:** FR-24, FR-31  
**Difficulty:** good first issue

Generate and publish schema/report-1.0.0.json for the findings report and validate sample reports against it in a test.

## Acceptance criteria

- [ ] Schema file committed
- [ ] Test validates a real report and rejects a broken one

## Likely files

- `schema/`
- `crates/core/tests/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I27] Publish the findings schema as a JSON Schema file' 'docs,schema,good first issue' 'M5 CI and developer experience' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I28  
**Milestone:** M5 CI and developer experience  
**Requirements:** FR-29  
**Difficulty:** good first issue

Document and test running the CLI from examples/sample-registry so the bundled zk-sentinel.toml is used, and measure and record the time from clone to first report.

## Acceptance criteria

- [ ] Measured timings recorded in docs/STATUS.md
- [ ] A test for the auto-detected config

## Likely files

- `crates/cli/tests/cli.rs`
- `docs/STATUS.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I28] Make `check` runnable from the example directory with its own config' 'cli,docs,good first issue' 'M5 CI and developer experience' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I29  
**Milestone:** M6 Corpus expansion  
**Requirements:** FR-26, FR-20  
**Difficulty:** intermediate

Add a verifier or pool whose cost grows with attacker input (for example unbounded public inputs) and an exploit that exceeds the configured budget. The kit must report ZKS-BUDGET-EXCEEDED on the vulnerable variant and nothing on the fixed one.

## Acceptance criteria

- [ ] Exploit and kit tests
- [ ] Case added to cases.json with all required fields

## Likely files

- `corpus/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I29] Corpus case for resource exhaustion (worst-case verification)' corpus 'M6 Corpus expansion' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I30  
**Milestone:** M6 Corpus expansion  
**Requirements:** FR-26, FR-18  
**Difficulty:** research

Define a measurable example (for example an amount or timing that links deposits and withdrawals) and a detection or manual-checklist path for it. If it is not detectable, add it as a documented manual case.

## Acceptance criteria

- [ ] Documented decision
- [ ] If detectable: exploit and kit tests

## Likely files

- `corpus/`
- `docs/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I30] Corpus case for a false privacy claim' corpus,research 'M6 Corpus expansion' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I31  
**Milestone:** M6 Corpus expansion  
**Requirements:** FR-27  
**Difficulty:** intermediate

Review public fixed ZK bugs (for example from zksecurity/zkbugs and 0xPARC/zk-bug-tracker) and reproduce those that map to Soroban verifier or pool logic. Record source, commit and license. Do not publish anything unfixed or without the maintainers' permission.

## Acceptance criteria

- [ ] At most one case per PR
- [ ] Source and commit recorded in cases.json
- [ ] License of the source checked

## Likely files

- `corpus/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I31] Add already-public, fixed real-world bugs as corpus cases (with permission)' corpus,research 'M6 Corpus expansion' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I32  
**Milestone:** M6 Corpus expansion  
**Requirements:** FR-26  
**Difficulty:** good first issue
**Depends on:** ZKS-I22 (open it first)

Add a CI job that runs the corpus summary and fails if any vulnerable variant is missed or any fixed variant has findings, keeping the self-authored notice in the output.

## Acceptance criteria

- [ ] CI job added
- [ ] The self-authored notice stays in the artifact

## Likely files

- `.github/workflows/`
- `corpus/tests/summary.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I32] Strengthen the corpus summary into a CI regression gate' 'ci,corpus,good first issue' 'M6 Corpus expansion' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I33  
**Milestone:** M7 Release readiness  
**Requirements:** NFR-10  
**Difficulty:** owner decision

The license is undecided. Review Apache-2.0 versus MIT, dependency compatibility (arkworks is MIT/Apache, soroban-sdk is Apache-2.0) and the vendored SARIF schema test file, then add the LICENSE file and update README and CONTRIBUTING. Do this before accepting outside contributions.

## Acceptance criteria

- [ ] LICENSE added
- [ ] README and CONTRIBUTING updated
- [ ] Vendored test data redistribution terms confirmed or replaced

## Likely files

- `LICENSE`
- `README.md`
- `CONTRIBUTING.md`
- `crates/core/tests/data/`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I33] Owner decision: choose and add a license' governance,owner 'M7 Release readiness' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I34  
**Milestone:** M7 Release readiness  
**Requirements:** NFR-10  
**Difficulty:** good first issue

Check GitHub slug, crates.io names (soroban-zk-sentinel-*), the zk-sentinel binary name and trademark/domain concerns. Report findings; do not rename anything without a separate plan.

## Acceptance criteria

- [ ] Written report in the issue
- [ ] No code changes

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I34] Check repository, crate and CLI name availability' 'governance,good first issue' 'M7 Release readiness' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I35  
**Milestone:** M7 Release readiness  
**Requirements:** NFR-06  
**Difficulty:** research

Verify which protocol is live on mainnet and testnet and whether CAP-74, CAP-75 and CAP-80 semantics changed. Update the assumptions printed in reports and docs/RESEARCH_LEDGER.md.

## Acceptance criteria

- [ ] Ledger entry with sources and dates
- [ ] Report assumption text updated if needed

## Likely files

- `docs/RESEARCH_LEDGER.md`
- `crates/cli/src/lib.rs`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I35] Resolve the Protocol 28 and later ZK host-function status' research 'M7 Release readiness' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I36  
**Milestone:** M7 Release readiness  
**Requirements:** NFR-11  
**Difficulty:** owner decision

Enable GitHub private vulnerability reporting (or add a monitored address) and complete the contact section of SECURITY.md.

## Acceptance criteria

- [ ] SECURITY.md has a working contact
- [ ] Reporting path tested

## Likely files

- `SECURITY.md`

## Before you start

Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.
ZKS_EOF
create '[ZKS-I36] Responsible-disclosure contact and private vulnerability reporting' governance,security 'M7 Release readiness' "$BODY"
