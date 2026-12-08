<!--
Thank you for contributing. A pull request is accepted when every box below is true or explained.
Delete nothing: write "N/A" and a reason where a section does not apply.
-->

## Summary

What does this change and why? (one to three sentences)

Closes #
Backlog ID (for example ZKS-I012):
Requirement IDs (for example FR-05, NFR-02):

## Dependencies

- [ ] Every issue this one is blocked by is **merged into `main`** (list them): #
- [ ] My branch is based on current `main`, not on someone else's unmerged branch
- [ ] The issue was assigned to me (or I asked and the maintainer agreed)

## Type of change

- [ ] bug
- [ ] enhancement
- [ ] feature
- [ ] documentation
- [ ] refactor (no behaviour change)
- [ ] performance
- [ ] research (no code)
- [ ] testing / coverage / regression
- [ ] benchmark / reproducibility

## Areas touched

- [ ] cryptography
- [ ] groth16
- [ ] soroban
- [ ] verifier
- [ ] pool
- [ ] corpus
- [ ] checks
- [ ] static-analysis
- [ ] fuzzing
- [ ] cli
- [ ] reporting
- [ ] ci

## Scope

- [ ] One small patch: a single behaviour and the tests that validate it
- [ ] Only the files named in the issue changed (or I explain why below)
- [ ] No unrelated refactors, renames or formatting changes
- [ ] Public behaviour, rule IDs, report and configuration formats are unchanged, or the change is described below and versioned
- [ ] No existing test was weakened, deleted or loosened

## Tests

- [ ] Positive case
- [ ] Negative case
- [ ] Boundary values
- [ ] Malformed or hostile input
- [ ] Regression case for any bug fixed
- [ ] Determinism (same seed, same result)
- [ ] Integration through real Soroban test invocation, where behaviour touches a contract
- [ ] The new tests fail without my change

## Verification (paste the real output)

```text
$ cargo fmt --all -- --check
$ cargo clippy --workspace --all-targets --all-features -- -D warnings
$ cargo test --workspace --all-features
```

Also run and paste if relevant: `cargo audit` (dependencies changed), `python3 scripts/render_backlog.py` and `ZKS_REGENERATE_DOCS=1 cargo test -p soroban-zk-sentinel-core --test checklist` (generated documents changed).

Toolchain and platform used:

## Safety and security

- [ ] No `unwrap`, `expect` or unchecked indexing on attacker-controlled data; input sizes, counts, recursion and run time are bounded
- [ ] No network access; fixtures are data, never executable code
- [ ] No secrets, keys or private audit material anywhere (code, tests, logs, this text)
- [ ] Anything the change cannot check is reported as `unsupported` or `skipped` with a reason, never silently
- [ ] No wording that calls a clean run secure, safe, audited or bug-free
- [ ] No new dependency, or it is justified, pinned, license-checked and `cargo audit` is clean
- [ ] Detector changes: could this cause false positives or false negatives? Tests cover both directions and the reference crate and contracts still produce no findings
- [ ] Exploit material is limited to synthetic cases or already-fixed public bugs; nothing unfixed is published (see SECURITY.md)

## Documentation

- [ ] Docs updated (list files)
- [ ] Generated files regenerated and committed
- [ ] CHANGELOG entry added for user-visible changes

## Limitations and follow-ups

What does this not do? What should be a separate issue?

## AI assistance disclosure

- [ ] No AI tool was used
- [ ] An AI tool assisted (name it and say how). I reviewed every line and take responsibility for it

## Commit hygiene

- [ ] Conventional Commit subject (`feat:`, `fix:`, `test:`, `docs:`, `refactor:`, `security:`, `build:`, `chore:`)
- [ ] Commit body names the requirement IDs, what changed and the limitations
- [ ] No `Co-authored-by` trailers

## Notes for reviewers
