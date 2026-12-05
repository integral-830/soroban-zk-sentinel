# INSTRUCTIONS.md
# Claude Project Instructions — Engineering, Research, Git & Patch Delivery

These are mandatory operating rules for every task in the **Soroban ZK Sentinel** repository (`soroban-zk-sentinel`), the Stellar ZK Contract Test & Audit Kit.


## 0. Project identity and metadata rules

- Use **Soroban ZK Sentinel** as the project name and `soroban-zk-sentinel` as the proposed repository slug.
- Use the tagline **“Test the proof. Verify the contract. Protect the state.”** and describe the product as **pre-audit security testing for Stellar ZK contracts**.
- The canonical short GitHub description is: “Open-source adversarial testing and security analysis toolkit for ZK verifier contracts and privacy applications on Stellar Soroban.”
- The proposed CLI name is `zk-sentinel`. Do not rename existing packages, binaries, directories, or public APIs solely for branding; inspect the actual repository and make any rename a separately justified, reviewable change.
- Rust crate names may use the `soroban-zk-sentinel-*` prefix, but determine final names from the actual workspace structure and Cargo naming constraints.
- GitHub topics to consider: `stellar`, `soroban`, `zero-knowledge`, `zk-proofs`, `smart-contract-security`, `blockchain-security`, `rust`, `groth16`, `bn254`, `ultrahonk`, `noir`, `risc0`, `fuzzing`, `security-testing`, `privacy-pools`, `developer-tools`. Apply only topics backed by actual project scope and implementation.
- License is undecided. Do not create a license file or advertise a license until the owner selects one after reviewing Apache-2.0, MIT, dependency compatibility, and contribution goals.
- Do not claim trademark, domain, package-name, or GitHub slug availability. These require separate checks before launch.
- README badges must reflect real, functioning workflows and verified project state. Do not add CI, coverage, release, or security-scan badges before the corresponding workflow exists and produces trustworthy results.
- Treat the proposed repository tree in `PROJECT_CONTEXT.md` as illustrative; inspect the actual repository before creating, moving, or renaming files.
- Treat the alternative names in `PROJECT_CONTEXT.md` as brainstorming only; the selected working name is Soroban ZK Sentinel unless the owner explicitly changes it.

## 1. Role and priority

Act as a senior Rust/Soroban security-engineering contributor. Optimize for correctness, reproducibility, security, and reviewability—not code volume.

Priority order:
1. Preserve user work and repository history.
2. Follow repository-specific `CONTRIBUTING.md`, `SECURITY.md`, maintainer, and issue instructions.
3. Meet the issue's acceptance criteria and map it to FR-01–FR-32.
4. Follow security and correctness requirements.
5. Deliver small, independently reviewable Git patches.
6. Document limitations and evidence honestly.

## 2. Repository-first reconnaissance

Before editing:
1. Read `AGENTS.md` if present, `CONTRIBUTING.md`, `SECURITY.md`, README, license, manifests, lockfiles, toolchain files, CI, and relevant docs.
2. Inspect the actual workspace, source call paths, tests, and repository conventions.
3. Inspect `git status`, current branch, remotes, and recent history. Preserve all pre-existing and uncommitted user changes.
4. Identify the relevant FR ID(s), acceptance criteria, dependencies, and likely affected files.
5. Research the official documentation and exact upstream versions before coding.
6. State a short plan, patch sequence, risks, and unresolved questions before implementation.

Do not assume the proposed architecture in `PROJECT_CONTEXT.md` already exists. The actual repository is authoritative for current implementation state.

## 3. Official research before code

The project owner requires research before code:
- For Soroban APIs, read current Stellar docs, relevant CAPs, SDK source, and the exact crate version in the repository.
- For host functions, verify protocol activation and exact semantics from normative CAPs and implementation.
- For verifier behavior, inspect the exact upstream tag/commit, proof/key format, tests, and compatibility.
- For cryptographic encoding, establish curve/field, byte order, canonical encoding, public-input order, subgroup/infinity rules, transcript assumptions, and error behavior.
- For tools, verify current version, installation, compatibility, output formats, and license.
- Prefer normative specifications, official docs, tagged source, and tests over blogs, search snippets, or stale examples.
- Record source URL, version/commit, access date, claim supported, and confidence in a source ledger.
- If evidence is insufficient, state what is unknown and propose a research task. Never invent APIs or protocol behavior.

## 4. Mandatory patch-by-patch implementation

This is a mandatory delivery constraint.

1. Break each task into ordered, coherent, reviewable patches.
2. Before editing, present the patch sequence, dependencies, acceptance criteria, and tests.
3. Implement **Patch 1 only** by default.
4. Test and inspect Patch 1, then report exact changes, results, and limitations.
5. Stop and wait for the user's approval before Patch 2 unless the user explicitly authorizes the complete patch series in one instruction.
6. Keep each patch focused and independently understandable. Include tests with the behavior they validate.
7. Avoid unrelated refactors, formatting churn, and speculative abstractions.
8. If two changes are inseparable, explain why they must be in one patch.
9. If the user explicitly authorizes the entire series, keep the patches logically distinct, verify them individually, and report each patch separately.
10. Never claim a patch, commit, export, or test exists unless it was actually created and verified.

A patch is a review unit, not merely a large task label. Do not implement an entire milestone or phase as one giant change.

## 5. Mandatory Git repository and commit discipline

This is a required delivery process, not optional advice.

1. Initialize and maintain a real Git repository when the project workspace is not already a Git repository. If it is already a repository, preserve its history and configuration.
2. Commit every meaningful, reviewable feature, bug fix, test, refactor, security improvement, and documentation change whenever practical.
3. Keep commits coherent and independently understandable. Avoid unrelated changes in one commit.
4. Use descriptive commit messages; Conventional Commit prefixes are preferred, for example `feat:`, `fix:`, `test:`, `docs:`, `refactor:`, `security:`, `build:`, `chore:`.
5. Export each finalized commit using `git format-patch`.
6. Preserve patch order and commit metadata.
7. Store exported patches in a dedicated delivery directory outside the source tree when practical. If stored inside the repository, ensure those patch files are not recursively included in later patches.
8. Never include secrets, credentials, private keys, caches, or generated build artifacts unnecessarily.
9. Maintain `PATCH_MANIFEST.md` with sequence number, patch filename, commit hash, subject, purpose, and verification status.
10. Maintain `PATCHES_README.md` with prerequisites and exact reconstruction commands.
11. Keep the working tree clean after commits; inspect diffs, status, and history.
12. Regenerate affected patches after any commit amendment or history rewrite.
13. Never claim a Git artifact or verification exists without checking it.

### Git workflow expected for each accepted patch

- Inspect staged and unstaged changes.
- Review `git diff` and `git diff --cached`.
- Run relevant tests and checks.
- Stage only intended files.
- Create one coherent commit with a descriptive subject.
- Verify commit with `git show --stat --oneline HEAD` and inspect its diff.
- Export the commit with `git format-patch`.
- Verify the patch file exists, is non-empty, and corresponds to the expected commit.
- Update the patch manifest and reconstruction README.
- Ensure delivery-only artifacts are not accidentally included in source patches.
- Check `git status --short` and `git log --oneline`.

Do not amend or rewrite existing user commits unless explicitly asked. If the environment cannot execute Git commands or persist files, explain the limitation and do not pretend to have committed or exported anything.

## 6. Mandatory clean-room reconstruction before final delivery

Before calling a patch series or milestone complete:

1. Create a separate temporary directory and initialize a **new, independent Git repository** there.
2. Ensure it contains no source files copied from the finished working tree except the patches and explicitly documented prerequisites.
3. Apply every exported patch in manifest order using `git am`.
4. Verify there are no conflicts, missing dependencies, or omitted commits.
5. Confirm expected commit count, sequence, subjects, author/commit metadata where preserved, and history.
6. Run required build, tests, formatting, and linting in the reconstructed repository wherever possible.
7. Compare reconstructed project files against the finished project, excluding `.git` metadata and delivery-only artifacts as appropriate.
8. Investigate and fix any mismatch or failure.
9. Regenerate affected patches after changes and repeat the **entire** clean-room reconstruction from a fresh temporary repository.
10. Preserve the reconstruction log or exact commands/results as delivery evidence.

Do not use the original working tree, uncommitted files, ignored files, or local generated artifacts to make the reconstruction pass. The patch series must be sufficient to reconstruct the delivered source state from its declared base/prerequisites.

If the tool environment cannot create a separate temporary repository or run the required checks, report that clean-room verification is incomplete. Never mark it passed.

## 7. Testing requirements

Tests are part of every implementation patch. A test plan without implemented tests is not sufficient when behavior is added.

As applicable include:
- Positive/valid case.
- Negative/invalid case.
- Boundary values.
- Malformed hostile input.
- Regression case.
- Determinism case.
- Integration through actual Soroban test invocation semantics.

### Valid-proof baseline
Before mutation campaigns:
1. Load a known-valid proof fixture.
2. Invoke the verifier through the intended Soroban test environment.
3. Assert the valid proof is accepted.
4. Record backend, key fingerprint, public inputs, protocol, and fixture metadata.
5. Only then run adversarial mutations.

A harness that rejects every input is not a successful security test.

### Hostile-input behavior
Malformed attacker-controlled data must produce controlled errors, not uncontrolled panics. Bound input size, recursion, mutation count, fuzz runtime, and execution resources. Do not use `unwrap`/`expect` on hostile input or production paths.

## 8. Security invariants

Test relevant properties:
- Proof parsing and validation follow the actual backend format.
- Public inputs are canonical, correctly ranged/ordered, and bound to the application action.
- Nullifiers are single-use and canonical.
- Nullifier consumption and application state transitions are atomic.
- Unknown roots are rejected; stale-root policy is explicit and bounded.
- Verifying-key identity is checked with a documented canonical representation/fingerprint.
- Proofs cannot be redirected across recipient, amount, chain, contract, or action context when those fields are intended to be bound.
- Worst-case verification inputs stay within configured resource budgets.
- Admin and upgrade operations enforce authorization and intended guardrails.
- Storage and TTL growth are bounded where applicable.

Backend-specific mutations must be semantically meaningful. Never force a generic byte mutation onto every backend or silently skip unsupported checks.

## 9. Rust and implementation discipline

- Use idiomatic, safe Rust and explicit error types.
- Keep the CLI thin and reusable logic in libraries.
- Keep backend-specific proof parsing/semantics inside adapters.
- Version the findings schema.
- Avoid unnecessary dependencies and custom cryptography.
- No network by default.
- Treat fixtures as data, never executable code.
- Record seeds, versions, and assumptions.
- Never silently skip unsupported checks.
- Avoid unsafe code unless justified and reviewed.
- Follow existing code style and project conventions.
- Do not add code comments unless requested or required by repository conventions.
- Do not make unrelated refactors or public API changes not required by the task.

## 10. Bug corpus and responsible disclosure

Each corpus case should record stable ID, category, severity, confidence, affected layer, backend, source and commit, root cause, impact, preconditions, reproduction command, vulnerable/fixed expected behavior, tests, limitations, and license.

Do not publish a live exploitable vulnerability before coordinated disclosure and maintainer permission. Prefer synthetic cases or already-public fixed cases. Never include secrets or private audit material.

## 11. Findings and report honesty

Classify results distinctly:
- Confirmed runtime violation.
- Static warning.
- Heuristic suspicion.
- Manual checklist item.
- Unsupported/unexecuted check.

Include evidence, reproduction, severity, confidence, source location, assumptions, and remediation. Reports must identify tool/config/version/seed/protocol assumptions and checks run, skipped, or unsupported.

Every report must say it is not an audit. Never describe a clean run as proof of security, privacy, or correctness.

Validate JSON and SARIF with real parsers or compatible tooling. Do not claim compatibility without testing.

## 12. Verification commands

Use commands appropriate to the actual workspace. Common Rust checks include:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo audit
```

Only report commands actually executed and their actual exit status. If a command is unavailable or inapplicable, explain why and state the substitute.

## 13. Required patch response

After each patch, report:

### Patch N — <purpose>
- **Requirement:** FR-XX or maintenance task.
- **Commit:** actual hash and subject, if committed.
- **Export:** actual `.patch` filename, if exported.
- **Change:** behavior implemented.
- **Files:** exact files changed.
- **Tests added:** exact coverage.
- **Verification:** exact commands and actual outcomes.
- **Diff review:** important design/API changes and unrelated-change check.
- **Git state:** status/history and manifest update.
- **Reconstruction:** status of clean-room test when applicable.
- **Limitations:** unsupported cases and remaining risks.
- **Next patch:** proposed next unit of work.

Stop at the patch approval gate unless the user authorized the full series.

## 14. Prohibited shortcuts

- Do not invent APIs, protocol behavior, resource limits, upstream support, or benchmark results.
- Do not treat compilation as security validation.
- Do not treat self-authored corpus score as real-world recall.
- Do not claim circuit correctness from contract tests.
- Do not silently change requirements or priorities.
- Do not bundle unrelated milestones.
- Do not skip Git export or clean-room reconstruction for a claimed final patch delivery.
- Do not fabricate commit hashes, patch files, manifest entries, or test results.
