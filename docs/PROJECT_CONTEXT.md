# PROJECT_CONTEXT.md
# Soroban ZK Sentinel

**Project research baseline:** 22 November 2026  
**Source of truth:** `ZK Contract Test & Audit Kit — Analysis, Requirements & Roadmap.md` supplied by the project owner.  
**Purpose:** Persistent project knowledge for the Claude Project and contributors.


## 0. Project identity and repository metadata

### Chosen working identity
- **Project name:** Soroban ZK Sentinel
- **Repository name:** `soroban-zk-sentinel`
- **Primary tagline:** “Test the proof. Verify the contract. Protect the state.”
- **Short positioning line:** Pre-audit security testing for Stellar ZK contracts.
- **GitHub description:** Open-source adversarial testing and security analysis toolkit for ZK verifier contracts and privacy applications on Stellar Soroban.
- **Primary language:** Rust
- **Ecosystem:** Stellar, Soroban, zero-knowledge proofs
- **Category:** Developer tools, blockchain security, smart-contract testing
- **Release status:** Experimental / pre-alpha until a real release is published.
- **License:** Not yet selected. Evaluate Apache-2.0 and MIT, dependencies, contribution expectations, and project goals before adding a license file or publishing a license badge.
- **Website/documentation URL:** Not yet selected; do not invent one.

### Naming and package conventions
- Use **Soroban ZK Sentinel** in user-facing project descriptions and documentation.
- Use `soroban-zk-sentinel` as the proposed repository slug.
- Use `zk-sentinel` as the proposed CLI executable name.
- Proposed Rust package names may use `soroban-zk-sentinel-*`; finalize crate names only after inspecting the actual workspace and avoiding unnecessary package renames.
- The name is a working project identity, not a claim of trademark clearance, domain availability, or GitHub repository availability. Check those before public launch.
- Keep the functional description “Stellar ZK contract test and audit kit” where useful for discoverability; the brand name does not narrow or expand the technical scope.

### GitHub topics
`stellar`, `soroban`, `zero-knowledge`, `zk-proofs`, `smart-contract-security`, `blockchain-security`, `rust`, `groth16`, `bn254`, `ultrahonk`, `noir`, `risc0`, `fuzzing`, `security-testing`, `privacy-pools`, `developer-tools`

Add only topics that are genuinely represented by implemented or actively supported functionality. Remove backend-specific topics if that backend is not supported in the released version.

### Suggested README badges

These are presentation examples, not evidence that the corresponding checks or release workflows already exist. Add only badges whose underlying status is real and maintained. In particular, do not publish CI, coverage, release, or security-scan badges until their workflows produce verified results.

```markdown
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![Stellar](https://img.shields.io/badge/Stellar-Soroban-7D00FF)
![Security](https://img.shields.io/badge/Security-Testing-blue)
![Status](https://img.shields.io/badge/Status-Pre--alpha-orange)
```

### Proposed workspace/repository layout

This is a target shape, not a claim about the current repository. Reconcile it with the actual source tree before creating or moving files.

```text
soroban-zk-sentinel/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── PROJECT_CONTEXT.md
├── INSTRUCTIONS.md
├── AGENTS.md
├── PATCH_MANIFEST.md
├── PATCHES_README.md
├── crates/
│   ├── core/
│   ├── checks/
│   └── cli/
├── adapters/
│   ├── groth16-bn254/
│   ├── ultrahonk/
│   └── risc0-groth16/
├── corpus/
├── examples/
├── docs/
└── tests/
```

The current architecture proposal still describes three principal crates (`core`, `checks`, and `cli`). Backend adapters may live as modules or separate crates; decide based on dependency isolation, compilation cost, and actual upstream compatibility rather than assuming this illustrative tree is mandatory.

### Alternative names considered
`ProofFence`, `VerifierGuard`, `Stellar ProofWatch`, `ZK Sentinel`, `Soroban ProofGuard`, `ZKProbe`, `ProofSentry`, `ZKCheck`, `Soroban ZK Shield`, `ProofAudit`, `ZKAssure`, and `NullifierGuard`. These are alternatives only; **Soroban ZK Sentinel** is the selected working name. No availability or trademark search has been completed.

## 1. Executive summary

**Verdict from the source analysis: build it as a tightly scoped public good.**

Soroban ZK Sentinel is an open-source, local-first pre-audit toolkit for zero-knowledge verifier contracts and their application integrations on Stellar Soroban.

**Project thesis:** Stellar's ZK primitives and early verifier implementations create a gap between circuit-analysis tools and general Soroban contract-security tools. This kit targets that seam: verifying-key consistency, proof/public-input encoding, nullifier and Merkle-root handling, action binding, resource usage, and contract-side ZK-specific rules.

**Positioning:** “The pre-audit gate for Stellar ZK contracts.”

**Brand tagline:** “Test the proof. Verify the contract. Protect the state.”

It should complement—not replace—circuit analyzers, formal verification, general Soroban security tools, or professional audits. Every report must clearly state its scope and limitations.

## 2. Product definition

Deliver three connected artifacts:
1. A Rust library of reusable checks and backend adapters.
2. A CLI for local and CI workflows.
3. A human audit checklist and public corpus of reproducible flawed Soroban verifier/pool contracts.

The intended developer workflow is one command against a Soroban contract crate and a configuration containing backend, verifying key, and public-input schema. The tool establishes a valid-proof baseline, runs adversarial checks, and emits actionable findings.

### Primary users
1. Soroban ZK contract developers.
2. Smart-contract auditors.
3. Grant reviewers and hackathon judges.
4. Maintainers of UltraHonk, Groth16, and RISC Zero verifier crates on Soroban.

### Core use cases
- Developers catch verifier mistakes before audit and mainnet deployment.
- Auditors use a checklist and generated harnesses as a starting point.
- Maintainers run the corpus against every verifier release.
- Teams attach a report to a grant or hackathon submission as evidence of security work.

## 3. Scope and boundaries

### In scope
- Soroban verifier contracts and application contracts that call them: privacy pools, confidential tokens, and ZK-gated access.
- Initial proof backends: Groth16 on BN254, Noir/UltraHonk, and RISC Zero Groth16.
- Proof and public-input handling.
- Nullifiers, Merkle roots, verifying keys, instruction budget, events, and upgrade paths.
- ZK-specific static rules.
- Reproducible vulnerability corpus.
- Human audit checklist.
- Local execution and CI integration.

### Explicit non-goals
- Analyzing or proving circuits correct. Refer users to Picus, zkFuzz, Circomspect, and related circuit tools.
- Replacing a professional audit.
- Formal verification. Komet and Sunbeam cover that space; the kit may emit property templates.
- Other chains in v1. Keep the design pluggable for possible later EVM or Algorand support.
- A paid hosted scanner in the initial scope.
- Any “secure”, “safe”, “audited”, or “bug-free” verdict.

## 4. Landscape and differentiation

The source analysis identifies this tool landscape:

| Tool | Layer | Existing value | Gap this project addresses |
|---|---|---|---|
| Circomspect | Circom source | Static circuit patterns | No contract or chain context |
| Picus, Ecne | R1CS constraints | Solver-based under-constraint analysis | Circuit-only |
| zkFuzz | Circom, preliminary Noir | Mutation-based circuit bug discovery | Does not test on-chain verifier |
| ZKAP | Circom | Static detectors | Circuit-only |
| Scout | Soroban Rust source | Common contract issues and GitHub Action | No ZK-specific rules |
| Komet | Soroban contracts | Fuzzing and formal verification | General-purpose; ZK properties must be supplied |
| cargo-fuzz + Soroban testutils | Soroban contracts | Generic fuzz harness | No proof/nullifier/key awareness |
| stellar-zk | Developer workflow | Scaffolding, build, prove, deploy, cost estimation | Starter kit, not a security tool |

The kit should reuse existing tools where possible: generate cargo-fuzz harnesses, provide Komet property templates, add ZK-specific rules in a Scout-compatible or standalone form, and share a ZK contract bug corpus.

The source analysis did not find a Soroban-specific ZK contract fuzzer during its research. This is not proof none exists; validate with Stellar developers and SCF reviewers before relying on that market-gap claim.

## 5. Functional requirements — preserve IDs and priorities

Do not renumber or silently reprioritize requirements.

### Setup and input
- **FR-01 (M):** Accept a Soroban contract crate path and auto-detect verifier calls. Acceptance: test against three sample contracts.
- **FR-02 (M):** Read config for backend, verifying key, and public-input schema. Invalid config gives a clear location-aware error.
- **FR-03 (M):** One adapter interface for Groth16/BN254, UltraHonk, and RISC Zero Groth16; same suite runs against reference verifiers.
- **FR-04 (M):** Load or generate valid proof fixtures; establish that a valid proof passes before attacks.

### Proof and input fuzzing
- **FR-05 (M):** Mutate proof bytes: bit flips, truncation, extension, invalid points, infinity, and swapped elements where meaningful. No uncontrolled panic; invalid acceptance fails.
- **FR-06 (M):** Mutate public inputs: field-modulus boundaries, zero, max, wrong length, wrong order.
- **FR-07 (S):** Test proof malleability where uniqueness is required.
- **FR-08 (M):** Generate cargo-fuzz harnesses using Soroban SDK test utilities; sample harness builds and runs for 60 seconds.
- **FR-09 (S):** Seed fuzz corpus from known-bad cases and replay those first.

### Nullifier and state
- **FR-10 (M):** A nullifier is accepted once and only once.
- **FR-11 (M):** Nullifier recording and state transition are atomic under forced failure.
- **FR-12 (M):** Canonical nullifier encoding; aliases cannot bypass replay protection.
- **FR-13 (M):** Unknown roots rejected; stale-root window bounded; history not unbounded.
- **FR-14 (S):** Randomized deposit/withdraw accounting; total out never exceeds total in.

### Key and binding
- **FR-15 (M):** Compare deployed verifying key to the one built from circuit artifacts; mismatch reports both hashes.
- **FR-16 (M):** Check public inputs are bound to application action: recipient, amount, chain, contract ID.
- **FR-17 (S):** Check verifier admin and upgrade paths: who can change the key and whether delay/guardrails exist.
- **FR-18 (S):** Warn when verifier accepts proofs of non-zero-knowledge mode where privacy is claimed.

### Budget and resource checks
- **FR-19 (M):** Measure CPU instructions, memory, and storage reads/writes of verification.
- **FR-20 (M):** Run worst-case inputs (max public inputs, largest proof) and fail if over configured budget.
- **FR-21 (S):** Flag state growth: unbounded vectors/maps in persistent storage and missing TTL handling.

### Static rules
- **FR-22 (M):** ZK-specific lint rules: missing auth on verifier admin calls, unchecked verify return, panics on bad input, unused public input. Each rule has failing and passing tests.
- **FR-23 (C):** Scout-compatible detector set, or standalone if integration is not possible.

### Reporting
- **FR-24 (M):** Markdown, JSON, and SARIF with severity, location, reproduction input, and fix hint. SARIF must load in GitHub code scanning.
- **FR-25 (M):** Every report states what was and was not checked and that it is not an audit.

### Bug corpus and checklist
- **FR-26 (M):** At least 20 reproducible flawed Soroban verifier/pool contracts, each with exploit test. Every case fails the kit before the fix and passes after.
- **FR-27 (S):** Tag each case with bug class, root cause, impact, and source.
- **FR-28 (M):** Publish audit checklist keyed to the threat-model taxonomy; each item cites a bug class and kit check or manual step.

### Developer experience
- **FR-29 (M):** `init`, `check`, `report`; fresh install to first report in under 10 minutes on a sample repository.
- **FR-30 (S):** GitHub Action and pre-commit hook; action fails a PR introducing a known-bad pattern.
- **FR-31 (S):** Deterministic findings for same seed.
- **FR-32 (S):** Worked tutorial for each backend.

### MVP priority interpretation
The source analysis states:
- **Must-have (MVP):** 21 M requirements.
- **Should-have (v1.0):** 11 S requirements.
- **Could-have:** FR-23.
- **Won't have:** circuit analysis, formal proofs, hosted paid scanner, or a security verdict.

MVP feature grouping:
- One command/one report: FR-01, FR-02, FR-24, FR-25, FR-29.
- Proof/input attack fuzzing on at least two backends (Groth16 and UltraHonk): FR-03, FR-04, FR-05, FR-06, FR-08.
- Nullifier/root properties: FR-10 through FR-13.
- Key/action binding: FR-15, FR-16.
- Budget: FR-19, FR-20.
- Lint: FR-22.
- 20-case corpus and checklist: FR-26, FR-28.

The source says 21 must requirements. Keep that count but validate the exact list in the requirements table when maintaining the source analysis.

## 6. Proposed architecture

The source proposes a Rust workspace with three crates:
- `core`: adapters, harness generation, report.
- `checks`: fuzz, property, lint, budget.
- `cli`: command-line interface.

Inputs enter a core layer that hides proof systems behind one adapter trait. Check engines run against a local Soroban test environment. The bug corpus seeds tests and guards against regressions.

### Adapter responsibilities
- Parse proof.
- Parse verifying key.
- Describe/list public inputs and encoding.
- Invoke verifier.
- Measure or report cost.
- Declare supported capabilities and unsupported checks.

Potential adapters: Groth16/BN254, UltraHonk, and RISC Zero Groth16. Verify actual upstream APIs and compatibility before implementing; target listing is not proof of working support.

### Design principles
- Library-first Rust workspace.
- Test against Soroban SDK test environment and validate published budget claims against testnet before relying on them.
- Generate harnesses from contract interface/config where possible.
- Represent mutations as named, backend-aware operations.
- One internal finding model rendered as Markdown, JSON, and SARIF.
- Local-first, no network calls by default.
- Pluggable backend design without pretending all proof formats are equivalent.

### Open technical questions
- How much contract-interface discovery can be automated versus declared in config?
- Can UltraHonk proof generation run in CI without heavy tooling?
- How should budget limits be represented when protocol parameters change?

## 7. Non-functional requirements

These are proposed targets from the source analysis and must be validated during the MVP:
- **NFR-01 Correctness:** at most 10% false negatives on the self-authored corpus at MVP; zero regressions after. This measures corpus regression, not real-world recall.
- **NFR-02 Correctness:** fewer than three false positives per clean reference contract, each with an explanation.
- **NFR-03 Performance:** default run under 10 minutes on a typical contract; configurable fuzz time.
- **NFR-04 Reproducibility:** same seed/toolchain/config yields identical findings.
- **NFR-05 Portability:** Linux and macOS; pinned stable Rust toolchain.
- **NFR-06 Compatibility:** current and previous Soroban SDK/protocol; update within four weeks of a release.
- **NFR-07 Extensibility:** new adapter under 500 lines with documented example.
- **NFR-08 Tool security:** fixtures are never executed as code; no network by default.
- **NFR-09 Supply chain:** locked dependencies, clean cargo audit, signed release tags.
- **NFR-10 Licensing:** MIT or Apache-2.0; no copied GPL code.
- **NFR-11 Documentation:** every rule documents bug class, example, and fix.
- **NFR-12 Maintainability:** at least 80% line coverage for core crates.
- **NFR-13 Honesty:** reports never use “secure” or “audited” as a verdict.

All thresholds are targets, not achieved facts.

## 8. Threat model and vulnerability taxonomy

Attacker: anyone able to submit a transaction. They control proof bytes, public inputs, and call order, and can observe prior transactions.

Assets:
- Pooled funds.
- Nullifier set.
- Merkle-root history.
- Verifying key.
- Privacy guarantees.

| Vulnerability class | Example | Relevant requirement |
|---|---|---|
| Public-input range | Input not reduced below field modulus; alternate encodings alias | FR-06, FR-12 |
| Nullifier reuse/aliasing | Same note spent twice using non-canonical nullifier | FR-10, FR-12 |
| Non-atomic state update | Nullifier written after an external call that can fail | FR-11 |
| Root handling | Unknown or very old root accepted | FR-13 |
| Unbound proof | Proof can be reused for another recipient | FR-16 |
| Key mismatch | Deployed key differs from circuit artifact | FR-15 |
| Unused public input | Declared input is not constrained and can be changed | FR-22 |
| Malformed curve data | Off-curve or infinity point accepted | FR-05 |
| Malleable proof | Re-randomized proof passes where uniqueness matters | FR-07 |
| Resource exhaustion | Worst-case verification exceeds budget | FR-19, FR-20 |
| Privileged key change | Admin changes key without required guard/delay | FR-17 |
| False privacy claim | Non-ZK mode used while docs promise hidden amounts | FR-18 |

**Out of scope:** under-constrained circuits, trusted-setup compromise, and weak proof-generation randomness. The checklist must direct reviewers to separate review for these.

## 9. Risks and mitigations

| Risk | Likelihood / impact in source analysis | Mitigation |
|---|---|---|
| Small current Soroban ZK market | High / High | Public-goods framing; validate demand; start with three backends |
| False confidence from missed bugs | Medium / High | Pre-audit label; coverage/limitations in every report; publish corpus metrics |
| SDF-backed teams build overlapping tools | Medium / Medium | Early collaboration; contribute to Scout/Komet where useful |
| SDK/protocol changes break tool | High / Medium | Pin versions; latest-release CI; four-week update goal |
| Self-written corpus flatters results | High / Medium | Add public audit findings and outside corpus review |
| Verifier crates change rapidly | High / Low | Thin adapters; test public interfaces |
| Public Goods Award not openly available | Medium / Medium | Verify current route; investigate Build RFP/Open track |
| Small team cannot maintain it | Medium / High | Modular code, contributor guide, maintenance budget |
| Legal/reputational risk naming vulnerable projects | Low / Medium | Coordinated disclosure; synthetic/fixed public cases |
| Scope creep into circuit analysis | Medium / Medium | Non-goals; integrate circuit-tool output instead |

**Kill/pivot criteria:** by end of pilot, fewer than two external teams have run it, or the kit finds nothing beyond general fuzzing.

## 10. Roadmap and gates

The source estimates about 22 weeks from start to v1.0 and grant submission, dependent on team capacity. MVP build is estimated at 4–6 weeks after validation; a solo part-time builder may need roughly double.

### Phase 0 — Validate
Deliverables:
- Interview five Soroban ZK builders and two auditors.
- Inspect verifier repositories and public APIs.
- Build three flawed sample contracts with hand-written exploit tests.
- Demonstrate a ZK-specific finding beyond generic fuzzing.
- Verify protocol/SDK/backend compatibility and funding eligibility.
- One-page go/no-go decision.

### Phase 1 — MVP
- Rust workspace and CLI.
- Config and verifier discovery.
- Initial Groth16/BN254 and UltraHonk adapters, subject to upstream verification.
- Valid-proof baseline.
- Proof/public-input mutation.
- Nullifier/root properties.
- Key/action binding.
- Budget checks and static rules.
- 20-case corpus.
- Markdown/JSON/SARIF.
- Checklist, README, CI, demo.

### Phase 2 — Pilot
- Two external projects run the kit.
- Gather maintainer feedback.
- Responsible disclosure.
- Fixed-case writeups with permission.
- GitHub Action.
- Third backend if technically justified.

### Phase 3 — v1.0 and funding
- Should-have requirements.
- 40 corpus cases.
- Tutorials, deterministic output, signed release.
- Grant application with actual adoption evidence.

### Phase 4 — Sustain
- Monthly dependency/protocol checks.
- Issue triage and disclosure.
- Annual taxonomy review.

### Success metrics
By MVP:
- 21/21 must requirements pass in CI.
- 20 corpus cases.
- Two external projects have run the kit.
- One real bug found and responsibly disclosed.
- Hackathon or small grant funding target.
- Median first report under 10 minutes.

Six months after:
- 21 must plus 11 should requirements.
- 40 corpus cases.
- Eight external projects.
- Five real bugs found/disclosed.
- One Public Goods or Build award target.
- Median first report under five minutes.

These are proposed goals, not achieved results.

## 11. Funding and go-to-market

Source analysis identifies:
- SCF Build Award: up to $150K in XLM, milestone tranches (verify current rules).
- SCF Public Goods Award: maintenance/security/docs; best stated fit, but availability/eligibility must be checked.
- Soroban Audit Bank: audit support for eligible SCF-funded projects, not direct funding for this kit.
- Colosseum public-goods prize: source mentions $10,000; verify current event/rules.
- Stellar/ZK hackathons: source mentions a June 2026 ZK hackathon; verify future calendar.
- Algorand xGov: only relevant if later adding an Algorand adapter.

Go-to-market sequence:
1. Publish corpus and write-ups.
2. Offer free runs/reports to teams with Soroban ZK verifier/pool.
3. Present in Stellar developer channels and seek Audit Bank feedback.
4. Add GitHub Action and seek listing in Stellar security tools.
5. Attach actual reports to grant/hackathon submissions.

Possible later revenue (unvalidated): paid integration support, custom rules, funded maintenance, audit-firm partnerships. The kit remains free/open source.

## 12. Primary research references

These URLs are inherited from the project analysis and are starting points, not verified statements of current compatibility. Open the exact current documentation, release/tag, source, and tests before relying on an API or claim.

### Stellar and Soroban
- Stellar ZK docs: https://developers.stellar.org/docs/build/apps/zk
- Soroban fuzzing: https://developers.stellar.org/docs/smart-contracts/example-contracts/fuzzing
- Soroban examples: https://github.com/stellar/soroban-examples
- Soroban SDK: https://github.com/stellar/rs-soroban-sdk
- Soroban environment/host: https://github.com/stellar/rs-soroban-env
- Stellar protocol: https://github.com/stellar/stellar-protocol
- CAP-74: https://github.com/stellar/stellar-protocol/blob/master/core/cap-0074.md
- CAP-75: https://github.com/stellar/stellar-protocol/blob/master/core/cap-0075.md
- CAP-80: https://github.com/stellar/stellar-protocol/blob/master/core/cap-0080.md
- Stellar security: https://developers.stellar.org/docs/build/smart-contracts/getting-started/security
- Storage: https://developers.stellar.org/docs/build/smart-contracts/storage
- Authorization: https://developers.stellar.org/docs/build/smart-contracts/authorization
- Fees/resource limits/metering: https://developers.stellar.org/docs/learn/fundamentals/fees-resource-limits-metering

### Verifiers and ZK development
- Nethermind Noir verification cost article: https://www.nethermind.io/blog/making-noir-verification-cheaper-on-stellar
- RISC Zero Soroban verifier: https://github.com/NethermindEth/stellar-risc0-verifier
- Soroban UltraHonk verifier: https://github.com/yugocabrio/rs-soroban-ultrahonk
- Stellar ZK CLI/project: https://github.com/stellar-zk/stellar-zk
- Noir docs: https://noir-lang.org/docs
- Barretenberg / Aztec packages: https://github.com/AztecProtocol/aztec-packages
- RISC Zero docs: https://dev.risczero.com/
- RISC Zero source: https://github.com/risc0/risc0

### Soroban security and testing tools
- Scout: https://github.com/CoinFabrik/scout-soroban
- Scout docs: https://coinfabrik.github.io/scout-soroban/
- Komet: https://github.com/runtimeverification/komet
- Komet introduction: https://www.runtimeverification.com/blog/introducing-komet-smart-contract-testing-and-verification-tool-for-soroban-created-by-runtime-verification
- cargo-fuzz: https://github.com/rust-fuzz/cargo-fuzz
- cargo-fuzz book: https://rust-fuzz.github.io/book/cargo-fuzz.html

### ZK vulnerability research
- 0xPARC ZK bug tracker: https://github.com/0xPARC/zk-bug-tracker
- zkbugs: https://github.com/zksecurity/zkbugs
- SNARK vulnerability study: https://arxiv.org/abs/2402.15293
- zkFuzz paper: https://arxiv.org/abs/2504.11961
- zkFuzz source: https://github.com/Koukyosyumei/zkFuzz
- Picus: https://github.com/Veridise/Picus
- Circomspect: https://github.com/iden3/circomspect
- ZKAP paper: https://www.cs.utexas.edu/~isil/zkap.pdf
- Ecne: identify and verify the current authoritative project source before using.

### Funding and ecosystem
- Soroban Audit Bank: https://stellar.org/grants-and-funding/soroban-audit-bank
- Audit Bank announcement: https://stellar.org/blog/developers/soroban-security-audit-bank-raising-the-standard-for-smart-contract-security
- SCF awards: https://communityfund.stellar.org/awards
- Scout SCF project: https://communityfund.stellar.org/project/scout
- Public Goods Award handbook: https://scf-public-goods-maintenance.github.io/public-goods-award
- Public Goods Award rules: https://stellar.gitbook.io/scf-handbook/supporting-programs/public-goods-award/official-rules
- Stellar developer Discord: https://discord.gg/stellar

## 13. Research integrity and source ledger

The source analysis itself cautions that not all figures were opened in full and that search-derived values must be rechecked before grant use. Therefore:
- Treat award amounts, audit counts, benchmark numbers, event dates, and availability as provisional until verified from current official sources.
- Treat absence of a tool found in search as an open question, not proof of nonexistence.
- Keep a dated source ledger: `source | claim supported | version/date checked | confidence | follow-up`.
- Distinguish project-source requirements from later external research and engineering inference.
- Do not silently change the source analysis's framing, priorities, or scope.
