# Pull request review guide

For maintainers. A pull request is merged only when every point below holds. The contributor-facing version is `.github/pull_request_template.md`.

## 1. Eligibility

1. The linked issue exists, was assigned to the author, and **every issue it is blocked by is merged into `main`**. If not, ask the author to wait; do not merge stacked work.
2. The change is one small patch for one issue. Ask for a split if it is not.
3. The license issue (ZKS-I001, ZKS-I002) is closed before any outside contribution is merged.

## 2. Checks

1. CI is green, or the contributor pasted real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
2. If dependencies changed: `cargo audit` and license checks were run and any advisory has a written decision.
3. If a generated document changed, it is regenerated and committed (the docs test and CI fail otherwise).

## 3. Correctness and scope

1. Only the files named in the issue changed, or the PR explains why.
2. No unrelated refactor, rename or formatting churn.
3. Public behaviour, rule IDs and report or configuration formats are unchanged unless the issue says otherwise; a format change bumps the schema version and keeps old versions readable or rejected explicitly.
4. No existing test was weakened. New tests fail without the change.
5. Tests cover, where they apply: positive, negative, boundary, hostile input, regression, determinism, and real Soroban invocation.

## 4. Safety and honesty

1. No `unwrap`, `expect` or unchecked indexing on attacker-controlled data. Sizes, counts, recursion and time are bounded.
2. No network access in tools or default tests. Fixtures are data. No secrets.
3. Nothing unsupported is silently skipped: it appears as an `unsupported` or `skipped` check with a reason.
4. No text calls a clean run secure, safe, audited or bug-free, and no self-authored score is presented as real-world recall.
5. Detector changes include tests for both a flaw that must be found and clean code that must not be flagged, and `reference/` still has zero findings.
6. New dependencies are justified, pinned and license-compatible.
7. Exploit material is synthetic or already fixed and public, with source and license recorded.

## 5. Research and documentation pull requests

1. Every external fact has a source URL, version or commit, access date and confidence in `docs/RESEARCH_LEDGER.md`.
2. Unknowns are stated as unknown; nothing is invented.
3. Commands in documentation were actually run (the PR says where and with which versions).

## 6. Commit and merge

1. Conventional Commit subject; body names requirement IDs and limitations.
2. **No `Co-authored-by` trailers.** AI assistance is disclosed in the PR text, not in trailers.
3. Merge with rebase-and-merge (or merge from your own git) so history stays linear and authorship is preserved. Avoid squash merges that rewrite authorship.

## 7. Common reasons to request changes

- The change is larger than the issue or touches unrelated files.
- A test was removed or loosened to make the build pass.
- A blocker issue is still open.
- Unsupported behaviour is hidden instead of reported.
- Output wording overclaims.
- Pasted verification output is missing or looks edited.
