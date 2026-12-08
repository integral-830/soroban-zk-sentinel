#!/usr/bin/env bash
# Creates one GitHub issue per backlog entry using the GitHub CLI.
# Blockers are written as real issue numbers (#N) because issues are created in dependency order.
# Usage: REPO=owner/name ./scripts/create_issues.sh        (dry run by default)
#        REPO=owner/name DRY_RUN=0 ./scripts/create_issues.sh
set -euo pipefail
: "${REPO:?set REPO=owner/name}"
DRY_RUN="${DRY_RUN:-1}"
declare -A NUM
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ "$DRY_RUN" = "0" ]; then gh auth status >/dev/null; "$HERE/create_labels.sh"; fi

ensure_milestone() {
  if [ "$DRY_RUN" = "0" ]; then gh api -X POST "repos/$REPO/milestones" -f title="$1" >/dev/null 2>&1 || true; fi
}

create() {
  local id="$1" title="$2" labels="$3" milestone="$4" deps="$5" body="$6"
  if [ "$DRY_RUN" = "1" ]; then
    printf "DRY RUN: %s [labels: %s] [milestone: %s] [blocked by: %s]\n" "$title" "$labels" "$milestone" "${deps:-none}"
    return
  fi
  local existing
  existing=$(gh issue list --repo "$REPO" --state all --limit 500 --json number,title --jq ".[] | select(.title == \"$title\") | .number" | head -n1)
  if [ -n "$existing" ]; then
    NUM[$id]="$existing"; echo "exists (#$existing), skipping: $title"; return
  fi
  if [ -n "$deps" ]; then
    IFS="," read -ra D <<< "$deps"
    for d in "${D[@]}"; do
      if [ -z "${NUM[$d]:-}" ]; then echo "error: blocker $d of $id has no issue number yet" >&2; exit 1; fi
      body="${body//\{\{$d\}\}/#${NUM[$d]}}"
    done
  fi
  ensure_milestone "$milestone"
  local url
  url=$(gh issue create --repo "$REPO" --title "$title" --body "$body" --milestone "$milestone" --label "$labels")
  NUM[$id]="${url##*/}"
  echo "created #${NUM[$id]}: $title"
}

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I001  
**Milestone:** M0 Governance  
**Requirements:** NFR-10  
**Labels:** difficulty: Easy, Priority: P0, documentation

## Dependencies

None. You can start now.

## Summary

No license is selected, so outside contributions would have unclear terms. The maintainer reviews Apache-2.0 versus MIT, dependency compatibility (arkworks MIT/Apache, soroban-sdk Apache-2.0) and contribution goals, then records the decision in this issue.

## What to do

1. Compare Apache-2.0 and MIT against the dependency licenses listed by `cargo tree`.
2. Write the decision and the reasoning as a comment on this issue.
3. Do not add the LICENSE file here; that is the next issue.

## Acceptance criteria

- [ ] A decision comment names the license and the reasons
- [ ] No repository files changed

## Do not

- Do not merge any outside pull request before this and the LICENSE issue are closed.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Maintainer task: only repository owners can complete this. Contributors should not start it.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I001 '[ZKS-I001] Decide the project license (maintainer decision)' 'difficulty: Easy,Priority: P0,documentation' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I002  
**Milestone:** M0 Governance  
**Requirements:** NFR-10  
**Labels:** difficulty: Easy, Priority: P0, documentation, good first issue

## Dependencies

- **Blocked by {{ZKS-I001}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add the chosen license text and replace the 'not yet selected' statements.

## What to do

1. Add `LICENSE` with the exact text of the chosen license.
2. Replace the License section in `README.md`.
3. Remove the license-status paragraph from `CONTRIBUTING.md` and the docs test assertion that expects it.

## Acceptance criteria

- [ ] LICENSE present and matches the decision
- [ ] README and CONTRIBUTING no longer say the license is unselected
- [ ] `cargo test -p soroban-zk-sentinel-core --test docs` passes after updating its expectations

## Likely files

- `LICENSE`
- `README.md`
- `CONTRIBUTING.md`
- `crates/core/tests/docs.rs`

## Do not

- Do not change any Cargo manifests in this issue.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I002 '[ZKS-I002] Add the LICENSE file and update README and CONTRIBUTING' 'difficulty: Easy,Priority: P0,documentation,good first issue' 'M0 Governance' ZKS-I001 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I003  
**Milestone:** M0 Governance  
**Requirements:** NFR-10  
**Labels:** difficulty: Medium, Priority: P1, research, testing, area: reporting

## Dependencies

- **Blocked by {{ZKS-I001}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

`crates/core/tests/data/sarif-schema-2.1.0.json` is test data copied from the OASIS sarif-spec repository; its redistribution terms were not reviewed.

## What to do

1. Read the OASIS sarif-spec repository license and the schema file header.
2. If redistribution is allowed, record the terms in `crates/core/tests/data/README.md`.
3. If not, fetch the schema in a documented, opt-in test step instead of vendoring it, keeping the default test run offline.

## Acceptance criteria

- [ ] Terms recorded or file replaced with an offline-safe alternative
- [ ] `cargo test -p soroban-zk-sentinel-core --test render` still validates SARIF

## Likely files

- `crates/core/tests/data/`
- `crates/core/tests/render.rs`

## Do not

- Tests must stay offline by default (no network).
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I003 '[ZKS-I003] Confirm redistribution terms of the vendored SARIF schema, or replace it' 'difficulty: Medium,Priority: P1,research,testing,area: reporting' 'M0 Governance' ZKS-I001 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I004  
**Milestone:** M0 Governance  
**Requirements:** NFR-10  
**Labels:** difficulty: Easy, Priority: P2, research, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Nothing in the project claims the slug, crate names (`soroban-zk-sentinel-*`), binary name `zk-sentinel`, domain or trademark are free.

## What to do

1. Check the GitHub slug, crates.io names and common package registries.
2. Check for obvious trademark conflicts and note the date of each check.
3. Report findings in a comment; do not rename anything.

## Acceptance criteria

- [ ] A dated report lists each name checked and the result
- [ ] No files changed

## Do not

- Do not rename packages, binaries or directories.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I004 '[ZKS-I004] Check availability of the repository slug, crate names and CLI name' 'difficulty: Easy,Priority: P2,research,good first issue,help-wanted' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I005  
**Milestone:** M0 Governance  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P0, documentation, security: High

## Dependencies

None. You can start now.

## Summary

SECURITY.md has no working contact. Enable GitHub private vulnerability reporting (or a monitored address) and fill in the contact section.

## What to do

1. Enable private vulnerability reporting in the repository settings (maintainer).
2. Replace the placeholder contact text in `SECURITY.md`.
3. Send a test report from a second account and confirm it arrives.

## Acceptance criteria

- [ ] SECURITY.md contains a working contact
- [ ] A test report was received

## Likely files

- `SECURITY.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Maintainer task: only repository owners can complete this. Contributors should not start it.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I005 '[ZKS-I005] Enable private vulnerability reporting and complete SECURITY.md' 'difficulty: Easy,Priority: P0,documentation,security: High' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I006  
**Milestone:** M0 Governance  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Document how maintainers review and merge: required checks, who may merge, merge strategy that never adds Co-authored-by trailers, and how to handle security-sensitive changes.

## What to do

1. Base it on `CONTRIBUTING.md` and `docs/PR_REVIEW_GUIDE.md`.
2. Describe rebase-and-merge as the default and explain why squash merges are avoided.
3. Link it from CONTRIBUTING.md.

## Acceptance criteria

- [ ] docs/MAINTAINERS.md exists and is linked
- [ ] No behaviour or code changes

## Likely files

- `docs/MAINTAINERS.md`
- `CONTRIBUTING.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I006 '[ZKS-I006] Write docs/MAINTAINERS.md (review and merge rules)' 'difficulty: Easy,Priority: P2,documentation,good first issue,help-wanted' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I007  
**Milestone:** M0 Governance  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Add a standard contributor code of conduct and the enforcement contact.

## What to do

1. Use the Contributor Covenant text unmodified except for the contact.

## Acceptance criteria

- [ ] File added and linked from README and CONTRIBUTING
- [ ] Contact points to the same channel as SECURITY.md or a stated alternative

## Likely files

- `CODE_OF_CONDUCT.md`
- `README.md`
- `CONTRIBUTING.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I007 '[ZKS-I007] Add CODE_OF_CONDUCT.md' 'difficulty: Easy,Priority: P3,documentation,good first issue,help-wanted' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I008  
**Milestone:** M0 Governance  
**Requirements:** NFR-09  
**Labels:** difficulty: Easy, Priority: P3, enhancement, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Keep line endings and indentation consistent across platforms so patches apply cleanly everywhere.

## What to do

1. Add `.editorconfig` matching rustfmt (4 spaces, LF, final newline).
2. Add `.gitattributes` with `* text=auto eol=lf` and mark generated files `linguist-generated`.
3. Run `cargo fmt --all -- --check` to confirm nothing changes.

## Acceptance criteria

- [ ] Files added
- [ ] `git ls-files --eol` shows LF for all tracked text files

## Likely files

- `.editorconfig`
- `.gitattributes`

## Do not

- Do not reformat any source files.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I008 '[ZKS-I008] Add .editorconfig and .gitattributes' 'difficulty: Easy,Priority: P3,enhancement,good first issue,help-wanted' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I009  
**Milestone:** M0 Governance  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Create a changelog following Keep a Changelog, with an Unreleased section and a note on referencing requirement IDs.

## What to do

1. Add `CHANGELOG.md` with an Unreleased section.
2. Document in `CONTRIBUTING.md` that user-visible changes add an entry.

## Acceptance criteria

- [ ] CHANGELOG.md exists
- [ ] CONTRIBUTING.md mentions it

## Likely files

- `CHANGELOG.md`
- `CONTRIBUTING.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I009 '[ZKS-I009] Add CHANGELOG.md skeleton and release-notes convention' 'difficulty: Easy,Priority: P3,documentation,good first issue,help-wanted' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I010  
**Milestone:** M0 Governance  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Explain what each label group means (difficulty, Priority, security, area, type) and how maintainers apply them.

## What to do

1. Use the label list in `scripts/create_issues.sh` as the source of truth.
2. Explain that `security: false-positive` and `security: false-negative` describe detector quality issues, and `security: soundness` describes issues that could make a report misleading.

## Acceptance criteria

- [ ] docs/LABELS.md lists every label with a one-line meaning
- [ ] Linked from CONTRIBUTING.md

## Likely files

- `docs/LABELS.md`
- `CONTRIBUTING.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I010 '[ZKS-I010] Document the label taxonomy in docs/LABELS.md' 'difficulty: Easy,Priority: P3,documentation,good first issue,help-wanted' 'M0 Governance' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I011  
**Milestone:** M1 CI and hygiene  
**Requirements:** FR-30  
**Labels:** difficulty: Easy, Priority: P0, feature, area: ci, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Create `.github/workflows/ci.yml` with one job that runs `cargo fmt --all -- --check`.

## What to do

1. Use `permissions: contents: read` at workflow level.
2. Pin the Rust toolchain to the version in `rust-toolchain.toml`.
3. Trigger on pull requests and pushes to `main`.

## Acceptance criteria

- [ ] Workflow passes on a fresh clone
- [ ] No secrets are used
- [ ] No README badge is added yet

## Likely files

- `.github/workflows/ci.yml`

## Do not

- Do not add any other job in this issue.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I011 '[ZKS-I011] Add the CI workflow with a formatting job' 'difficulty: Easy,Priority: P0,feature,area: ci,good first issue,help-wanted' 'M1 CI and hygiene' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I012  
**Milestone:** M1 CI and hygiene  
**Requirements:** FR-30  
**Labels:** difficulty: Easy, Priority: P0, feature, area: ci, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I011}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a job running `cargo clippy --workspace --all-targets --all-features -- -D warnings`.

## What to do

1. Reuse the toolchain setup from the formatting job.
2. Set `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_INCREMENTAL=0` to limit disk use.

## Acceptance criteria

- [ ] Job passes on main
- [ ] Job fails when a warning is introduced (show a test PR)

## Likely files

- `.github/workflows/ci.yml`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I012 '[ZKS-I012] Add the clippy job to CI' 'difficulty: Easy,Priority: P0,feature,area: ci,good first issue,help-wanted' 'M1 CI and hygiene' ZKS-I011 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I013  
**Milestone:** M1 CI and hygiene  
**Requirements:** FR-30  
**Labels:** difficulty: Medium, Priority: P0, feature, area: ci, help-wanted

## Dependencies

- **Blocked by {{ZKS-I012}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a job running `cargo test --workspace --all-features`. The Soroban dependencies are large, so keep the lean environment settings.

## What to do

1. Run with `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_INCREMENTAL=0`.
2. Set a job timeout (for example 45 minutes).
3. Upload nothing; keep the job read-only.

## Acceptance criteria

- [ ] All tests pass on main in CI
- [ ] The job stays under the timeout

## Likely files

- `.github/workflows/ci.yml`

## Do not

- Do not use `pull_request_target` or give the job write permissions.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I013 '[ZKS-I013] Add the test job to CI' 'difficulty: Medium,Priority: P0,feature,area: ci,help-wanted' 'M1 CI and hygiene' ZKS-I012 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I014  
**Milestone:** M1 CI and hygiene  
**Requirements:** FR-30  
**Labels:** difficulty: Easy, Priority: P2, performance, area: ci, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Reduce CI time with a dependency cache and cancel superseded runs.

## What to do

1. Add a cache keyed on `Cargo.lock`.
2. Add a `concurrency` group that cancels in-progress runs for the same ref.

## Acceptance criteria

- [ ] Second run is measurably faster (record both times in the PR)
- [ ] Cache is not written from forks

## Likely files

- `.github/workflows/ci.yml`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.
- Report only measured numbers with method, machine and versions. Do not extrapolate.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I014 '[ZKS-I014] Cache cargo dependencies and set concurrency in CI' 'difficulty: Easy,Priority: P2,performance,area: ci,good first issue,help-wanted' 'M1 CI and hygiene' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I015  
**Milestone:** M1 CI and hygiene  
**Requirements:** NFR-09  
**Labels:** difficulty: Medium, Priority: P1, testing, area: ci, security: High

## Dependencies

- **Blocked by {{ZKS-I011}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

`cargo audit` was never run (it could not be installed in the original environment). Add a scheduled and PR job and record the results.

## What to do

1. Install a pinned `cargo-audit` version.
2. Run it with the lockfile.
3. Record any advisory and the decision to accept or fix it in `docs/STATUS.md`.

## Acceptance criteria

- [ ] Job runs on PRs and weekly
- [ ] STATUS.md records the first run and any accepted advisories

## Likely files

- `.github/workflows/ci.yml`
- `docs/STATUS.md`

## Do not

- Never silence an advisory without writing the reason.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I015 '[ZKS-I015] Add a cargo audit job and record the first results' 'difficulty: Medium,Priority: P1,testing,area: ci,security: High' 'M1 CI and hygiene' ZKS-I011 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I016  
**Milestone:** M1 CI and hygiene  
**Requirements:** NFR-09, NFR-10  
**Labels:** difficulty: Medium, Priority: P2, enhancement, area: ci, security: medium

## Dependencies

- **Blocked by {{ZKS-I015}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I001}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Enforce an allowed-license list, ban duplicate or yanked crates, and restrict sources to crates.io.

## What to do

1. Add `deny.toml` using the chosen license policy.
2. Add a CI step running `cargo deny check`.

## Acceptance criteria

- [ ] `cargo deny check` passes on main
- [ ] A test PR adding a disallowed license fails

## Likely files

- `deny.toml`
- `.github/workflows/ci.yml`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I016 '[ZKS-I016] Add cargo-deny configuration for licenses, bans and sources' 'difficulty: Medium,Priority: P2,enhancement,area: ci,security: medium' 'M1 CI and hygiene' ZKS-I015,ZKS-I001 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I017  
**Milestone:** M1 CI and hygiene  
**Requirements:** NFR-09  
**Labels:** difficulty: Easy, Priority: P3, enhancement, area: ci, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I011}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Keep dependencies and actions updated through reviewed pull requests.

## What to do

1. Add `.github/dependabot.yml` with weekly cargo and github-actions updates.
2. Limit open PRs to a small number.

## Acceptance criteria

- [ ] File added
- [ ] Config validates in the GitHub UI

## Likely files

- `.github/dependabot.yml`

## Do not

- Dependabot PRs must still pass every check and review.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I017 '[ZKS-I017] Add Dependabot configuration for cargo and GitHub Actions' 'difficulty: Easy,Priority: P3,enhancement,area: ci,good first issue,help-wanted' 'M1 CI and hygiene' ZKS-I011 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I018  
**Milestone:** M1 CI and hygiene  
**Requirements:** FR-26  
**Labels:** difficulty: Easy, Priority: P1, testing, regression, area: ci, area: corpus, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

The corpus summary test already asserts that every vulnerable case is detected and every fixed case is clean. Make that visible as its own job.

## What to do

1. Add a job running `cargo test -p soroban-zk-sentinel-corpus --test summary`.
2. Print the Markdown summary (with its self-authored notice) to the job log.

## Acceptance criteria

- [ ] Job passes
- [ ] The self-authored notice appears in the log

## Likely files

- `.github/workflows/ci.yml`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I018 '[ZKS-I018] Run the corpus summary as a CI regression gate' 'difficulty: Easy,Priority: P1,testing,regression,area: ci,area: corpus,good first issue,help-wanted' 'M1 CI and hygiene' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I019  
**Milestone:** M1 CI and hygiene  
**Requirements:** FR-31  
**Labels:** difficulty: Easy, Priority: P2, reproducibility, area: ci, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

`docs/ISSUES_BACKLOG.md`, `scripts/create_issues.sh` and `docs/AUDIT_CHECKLIST.md` are generated. CI should regenerate them and fail on a diff.

## What to do

1. Run `python3 scripts/render_backlog.py` and `ZKS_REGENERATE_DOCS=1 cargo test -p soroban-zk-sentinel-core --test checklist`.
2. Fail if `git diff --exit-code` shows changes.

## Acceptance criteria

- [ ] A stale generated file makes the job fail (show a test PR)
- [ ] Fresh files pass

## Likely files

- `.github/workflows/ci.yml`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I019 '[ZKS-I019] Fail CI when generated documents are out of date' 'difficulty: Easy,Priority: P2,reproducibility,area: ci,good first issue,help-wanted' 'M1 CI and hygiene' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I020  
**Milestone:** M1 CI and hygiene  
**Requirements:** NFR-05  
**Labels:** difficulty: Medium, Priority: P1, reproducibility, area: ci

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

`rust-toolchain.toml` was never exercised: the original verification used Ubuntu's packaged Rust 1.97.1. Prove the pinned channel installs and builds with rustup.

## What to do

1. Use `rustup show` in CI to confirm the active toolchain matches the file.
2. If 1.97.1 is not available from rustup, propose the nearest stable release in the PR and update `rust-toolchain.toml` and docs together.

## Acceptance criteria

- [ ] CI log shows the pinned toolchain from rustup
- [ ] Docs state which toolchain source was verified

## Likely files

- `rust-toolchain.toml`
- `.github/workflows/ci.yml`
- `docs/STATUS.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I020 '[ZKS-I020] Verify the pinned toolchain with rustup in CI' 'difficulty: Medium,Priority: P1,reproducibility,area: ci' 'M1 CI and hygiene' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I021  
**Milestone:** M1 CI and hygiene  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a CI status badge only after the workflow has run green on main. Do not add coverage, release or security badges for workflows that do not exist.

## What to do

1. Add one badge that links to the workflow.
2. Verify it renders green.

## Acceptance criteria

- [ ] Badge present and green
- [ ] No badge for a workflow that does not exist

## Likely files

- `README.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I021 '[ZKS-I021] Add README badges for workflows that pass' 'difficulty: Easy,Priority: P3,documentation,good first issue,help-wanted' 'M1 CI and hygiene' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I022  
**Milestone:** M1 CI and hygiene  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P3, enhancement, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Provide an optional local hook so contributors catch formatting and lint errors before pushing.

## What to do

1. Add `.pre-commit-config.yaml` with local hooks for `cargo fmt --all -- --check` and `cargo clippy`.
2. Document installation in CONTRIBUTING.md.

## Acceptance criteria

- [ ] Hook runs locally and blocks a badly formatted commit
- [ ] CONTRIBUTING.md documents it

## Likely files

- `.pre-commit-config.yaml`
- `CONTRIBUTING.md`

## Do not

- The hook must not modify files.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I022 '[ZKS-I022] Add a pre-commit configuration for formatting and clippy' 'difficulty: Easy,Priority: P3,enhancement,good first issue,help-wanted' 'M1 CI and hygiene' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I023  
**Milestone:** M1 CI and hygiene  
**Requirements:** FR-29  
**Labels:** difficulty: Medium, Priority: P2, benchmark, area: cli

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

FR-29 asks for a first report in under ten minutes. Only the check duration was measured so far, not install time.

## What to do

1. Script clone, build and `check --crate-path examples/sample-registry` and time each step.
2. Record the numbers and the machine in `docs/STATUS.md`.

## Acceptance criteria

- [ ] Measured timings with hardware recorded
- [ ] The claim in docs matches the measurement

## Likely files

- `docs/STATUS.md`
- `scripts/`

## Do not

- Report measurements honestly even if they miss the target.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Report only measured numbers with method, machine and versions. Do not extrapolate.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I023 '[ZKS-I023] Measure and record time from clone to first report' 'difficulty: Medium,Priority: P2,benchmark,area: cli' 'M1 CI and hygiene' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I024  
**Milestone:** M2 Reporting  
**Requirements:** FR-24, FR-25  
**Labels:** difficulty: Medium, Priority: P1, refactor, area: reporting

## Dependencies

None. You can start now.

## Summary

Rule IDs are string constants spread over several crates. Add one registry (rule ID, title, class, requirement IDs, default fix hint) in core and a test that every known rule is registered.

## What to do

1. Create `crates/core/src/rules.rs` with a static table.
2. Add a test in `corpus/tests/cases_metadata.rs` that every rule used by the checks and lint crates is in the table.
3. Do not change any existing rule ID or finding text.

## Acceptance criteria

- [ ] Registry covers all 25 existing rules
- [ ] The test fails if a rule constant is missing from the table
- [ ] No change to report output

## Likely files

- `crates/core/src/rules.rs`
- `crates/core/src/lib.rs`
- `corpus/tests/cases_metadata.rs`

## Do not

- Do not rename rules or change report text.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I024 '[ZKS-I024] Add a central rule registry to core' 'difficulty: Medium,Priority: P1,refactor,area: reporting' 'M2 Reporting' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I025  
**Milestone:** M2 Reporting  
**Requirements:** FR-24, FR-31  
**Labels:** difficulty: Medium, Priority: P2, documentation, area: reporting

## Dependencies

None. You can start now.

## Summary

Describe report schema 1.0.0 as `schema/report-1.0.0.json` so integrations can validate reports.

## What to do

1. Write the schema to match `crates/core/src/report.rs` and `finding.rs`, including `additionalProperties: false`.
2. Document how it is versioned.

## Acceptance criteria

- [ ] Schema file committed
- [ ] It accepts a real report and rejects one with an unknown field

## Likely files

- `schema/report-1.0.0.json`
- `docs/ARCHITECTURE.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I025 '[ZKS-I025] Publish a JSON Schema for the findings report' 'difficulty: Medium,Priority: P2,documentation,area: reporting' 'M2 Reporting' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I026  
**Milestone:** M2 Reporting  
**Requirements:** FR-24  
**Labels:** difficulty: Easy, Priority: P2, testing, area: reporting, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I025}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Make the schema a tested contract.

## What to do

1. Generate a report with findings, checks and metadata in a test.
2. Validate it with the `jsonschema` dev-dependency.
3. Add a negative test with an unknown field and a wrong schema version.

## Acceptance criteria

- [ ] Both tests pass
- [ ] Schema drift fails the build

## Likely files

- `crates/core/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I026 '[ZKS-I026] Validate real reports against the published schema in a test' 'difficulty: Easy,Priority: P2,testing,area: reporting,good first issue,help-wanted' 'M2 Reporting' ZKS-I025 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I027  
**Milestone:** M2 Reporting  
**Requirements:** FR-24  
**Labels:** difficulty: Medium, Priority: P1, testing, area: reporting, area: ci

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

The SARIF output validates against the official schema but was never uploaded to GitHub.

## What to do

1. On a test repository, upload `zk-sentinel check --format sarif` output with the official upload action.
2. Record what GitHub accepts or rejects, with logs.

## Acceptance criteria

- [ ] Upload result and logs linked in the PR
- [ ] Any rejection is listed for the next issue

## Likely files

- `docs/STATUS.md`

## Do not

- Use a test repository; do not upload results containing real vulnerabilities in third-party code.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I027 '[ZKS-I027] Verify SARIF upload to GitHub code scanning' 'difficulty: Medium,Priority: P1,testing,area: reporting,area: ci' 'M2 Reporting' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I028  
**Milestone:** M2 Reporting  
**Requirements:** FR-24  
**Labels:** difficulty: Medium, Priority: P1, bug, area: reporting

## Dependencies

- **Blocked by {{ZKS-I027}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Apply whatever fixes the upload test found (locations, rule metadata, size limits).

## What to do

1. Reproduce each rejection in a unit test first.
2. Fix it and keep the schema validation tests passing.

## Acceptance criteria

- [ ] Upload succeeds
- [ ] A regression test exists for each fix

## Likely files

- `crates/core/src/sarif.rs`
- `crates/core/tests/render.rs`

## Do not

- If the upload test found nothing, close this issue with a comment.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I028 '[ZKS-I028] Fix SARIF problems found by the GitHub upload' 'difficulty: Medium,Priority: P1,bug,area: reporting' 'M2 Reporting' ZKS-I027 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I029  
**Milestone:** M2 Reporting  
**Requirements:** FR-24  
**Labels:** difficulty: Medium, Priority: P2, enhancement, area: reporting

## Dependencies

- **Blocked by {{ZKS-I027}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Stable fingerprints let GitHub de-duplicate alerts across runs.

## What to do

1. Compute a stable hash from rule ID, file, and a normalised message (no line numbers).
2. Add the value under `partialFingerprints` and test determinism.

## Acceptance criteria

- [ ] Fingerprint is identical across runs and unchanged when only line numbers move
- [ ] Schema validation still passes

## Likely files

- `crates/core/src/sarif.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I029 '[ZKS-I029] Add partialFingerprints to SARIF results' 'difficulty: Medium,Priority: P2,enhancement,area: reporting' 'M2 Reporting' ZKS-I027 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I030  
**Milestone:** M2 Reporting  
**Requirements:** FR-25  
**Labels:** difficulty: Easy, Priority: P2, enhancement, area: reporting, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Show counts of executed, skipped and unsupported checks near the top of the report.

## What to do

1. Add a small table before the detailed coverage section.
2. Add a test for counts and for the empty case.

## Acceptance criteria

- [ ] Counts are correct
- [ ] Report remains deterministic
- [ ] Existing render tests still pass

## Likely files

- `crates/core/src/render.rs`
- `crates/core/tests/render.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I030 '[ZKS-I030] Add a coverage summary table to the Markdown report' 'difficulty: Easy,Priority: P2,enhancement,area: reporting,good first issue,help-wanted' 'M2 Reporting' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I031  
**Milestone:** M2 Reporting  
**Requirements:** FR-25, FR-31  
**Labels:** difficulty: Medium, Priority: P2, reproducibility, area: reporting

## Dependencies

None. You can start now.

## Summary

Reports state the Soroban SDK version as a constant. Also record the rustc version and a hash of `Cargo.lock` when available, without failing when they are not.

## What to do

1. Add optional `assumptions` entries (never required).
2. Keep output deterministic for a given environment.

## Acceptance criteria

- [ ] Entries appear when available
- [ ] Missing values do not break reports

## Likely files

- `crates/cli/src/lib.rs`

## Do not

- Do not add timestamps; reports must stay reproducible.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I031 '[ZKS-I031] Record toolchain and dependency versions in report metadata' 'difficulty: Medium,Priority: P2,reproducibility,area: reporting' 'M2 Reporting' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I032  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-29  
**Labels:** difficulty: Easy, Priority: P2, feature, area: cli, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I024}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Print rule ID, title, class and requirement IDs from the registry.

## What to do

1. Add the subcommand and an option for machine-readable JSON.
2. Test exit code and output.

## Acceptance criteria

- [ ] Lists all registered rules
- [ ] JSON output parses

## Likely files

- `crates/cli/src/lib.rs`
- `crates/cli/tests/cli.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I032 '[ZKS-I032] Add `zk-sentinel rules` to list every rule' 'difficulty: Easy,Priority: P2,feature,area: cli,good first issue,help-wanted' 'M3 CLI and configuration' ZKS-I024 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I033  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-29  
**Labels:** difficulty: Easy, Priority: P3, feature, area: cli, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I032}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Show the description and fix hint for one rule, and the checklist items that cite it.

## What to do

1. Look up the rule in the registry and the checklist.
2. Exit 2 with a clear message for unknown IDs.

## Acceptance criteria

- [ ] Known rule prints details
- [ ] Unknown rule exits 2

## Likely files

- `crates/cli/src/lib.rs`
- `crates/cli/tests/cli.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I033 '[ZKS-I033] Add `zk-sentinel explain <RULE-ID>`' 'difficulty: Easy,Priority: P3,feature,area: cli,good first issue,help-wanted' 'M3 CLI and configuration' ZKS-I032 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I034  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-29  
**Labels:** difficulty: Easy, Priority: P2, testing, area: cli, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Exit codes 0, 1 and 2 are documented in the usage text. Test each documented path.

## What to do

1. Add table-driven tests in `crates/cli/tests/cli.rs` covering each `--fail-on` level and each error class.

## Acceptance criteria

- [ ] Every documented exit code is asserted
- [ ] No production code changes

## Likely files

- `crates/cli/tests/cli.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I034 '[ZKS-I034] Add a test matrix for exit codes' 'difficulty: Easy,Priority: P2,testing,area: cli,good first issue,help-wanted' 'M3 CLI and configuration' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I035  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-02, FR-29  
**Labels:** difficulty: Medium, Priority: P1, feature, area: cli, area: soroban

## Dependencies

None. You can start now.

## Summary

Allow the config to name the verifier entrypoint and argument style so runtime checks can later be built without Rust code. This issue only parses and validates.

## What to do

1. Add optional `[target.verifier]` with `function` (validated Soroban symbol) and `wasm` path fields.
2. Reuse the existing located-error mechanism (`file:line:column`).
3. Add valid, invalid, boundary and hostile-input tests.

## Acceptance criteria

- [ ] Errors point at the offending line and column
- [ ] Existing configs still parse

## Likely files

- `crates/core/src/config.rs`
- `crates/core/tests/config.rs`

## Do not

- No runtime behaviour in this issue.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I035 '[ZKS-I035] Parse a [target.verifier] section in the configuration' 'difficulty: Medium,Priority: P1,feature,area: cli,area: soroban' 'M3 CLI and configuration' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I036  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-02, FR-29  
**Labels:** difficulty: Medium, Priority: P1, feature, area: cli, area: pool

## Dependencies

- **Blocked by {{ZKS-I035}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Name the pool functions (deposit, withdraw, is_spent, balance) and an optional payout failure hook. Parsing and validation only.

## What to do

1. Add `[target.pool]` fields with the existing defaults.
2. Validate function names with the same rule as `is_valid_function_name`.

## Acceptance criteria

- [ ] Located errors for bad names
- [ ] Defaults equal today's `PoolAbi::default()`

## Likely files

- `crates/core/src/config.rs`
- `crates/core/tests/config.rs`

## Do not

- No runtime behaviour in this issue.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I036 '[ZKS-I036] Parse a [target.pool] section in the configuration' 'difficulty: Medium,Priority: P1,feature,area: cli,area: pool' 'M3 CLI and configuration' ZKS-I035 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I037  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-16  
**Labels:** difficulty: Medium, Priority: P2, enhancement, area: pool, area: soroban

## Dependencies

- **Blocked by {{ZKS-I036}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

The pool target assumes recipient = sha256(xdr(address)) with the top three bits cleared. Add a named encoding option, keeping this as the default.

## What to do

1. Add an enum of named encodings and a second encoding for tests.
2. Do not change the default behaviour.

## Acceptance criteria

- [ ] Default output unchanged for the reference pool
- [ ] A test with the second encoding passes

## Likely files

- `crates/checks/src/soroban_pool.rs`
- `crates/core/src/config.rs`

## Do not

- The reference and corpus pools must keep passing unchanged.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I037 '[ZKS-I037] Make the recipient scalar encoding configurable' 'difficulty: Medium,Priority: P2,enhancement,area: pool,area: soroban' 'M3 CLI and configuration' ZKS-I036 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I038  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-16  
**Labels:** difficulty: Easy, Priority: P2, enhancement, area: pool, area: soroban, good first issue

## Dependencies

- **Blocked by {{ZKS-I036}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Amounts are currently a big-endian u128 scalar. Add a named option with that default.

## What to do

1. Add the option and one alternative encoding for tests.

## Acceptance criteria

- [ ] Defaults unchanged
- [ ] Alternative encoding tested

## Likely files

- `crates/corpus/src/factory.rs`
- `crates/core/src/config.rs`

## Do not

- Do not alter the toy prover.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I038 '[ZKS-I038] Make the amount scalar encoding configurable' 'difficulty: Easy,Priority: P2,enhancement,area: pool,area: soroban,good first issue' 'M3 CLI and configuration' ZKS-I036 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I039  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-04  
**Labels:** difficulty: Easy, Priority: P1, feature, area: cli, good first issue

## Dependencies

None. You can start now.

## Summary

Allow the config to name a JSON fixture file. Parsing only: the loader is a separate issue.

## What to do

1. Add `[fixture] path` with located errors and tests.

## Acceptance criteria

- [ ] Valid and invalid forms tested
- [ ] Existing configs unaffected

## Likely files

- `crates/core/src/config.rs`
- `crates/core/tests/config.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I039 '[ZKS-I039] Parse a [fixture] section pointing at a valid-proof file' 'difficulty: Easy,Priority: P1,feature,area: cli,good first issue' 'M3 CLI and configuration' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I040  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-04  
**Labels:** difficulty: Medium, Priority: P1, feature, area: checks, security: medium

## Dependencies

- **Blocked by {{ZKS-I039}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Fixtures are data, never executable code. Define a JSON format (backend, proof hex, public inputs hex, protocol, source) and a loader that returns typed errors.

## What to do

1. Bound file size and number of inputs.
2. Reject unknown fields and non-hex data.
3. Round-trip test with the toy prover output.

## Acceptance criteria

- [ ] Hostile and oversize inputs return errors, never panics
- [ ] Round trip passes

## Likely files

- `crates/checks/src/fixture.rs`
- `crates/checks/src/lib.rs`

## Do not

- No network access; no executable content.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I040 '[ZKS-I040] Load valid-proof fixtures from JSON with strict bounds' 'difficulty: Medium,Priority: P1,feature,area: checks,security: medium' 'M3 CLI and configuration' ZKS-I039 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I041  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-04  
**Labels:** difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I040}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Describe each field with a complete example and the validation rules.

## What to do

1. Add `docs/FIXTURES.md` using a real generated example.

## Acceptance criteria

- [ ] Example parses with the loader (add a docs test)
- [ ] Linked from HARNESS.md

## Likely files

- `docs/FIXTURES.md`
- `docs/HARNESS.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I041 '[ZKS-I041] Document the fixture JSON format with an example' 'difficulty: Easy,Priority: P2,documentation,good first issue,help-wanted' 'M3 CLI and configuration' ZKS-I040 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I042  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-02, FR-16  
**Labels:** difficulty: Medium, Priority: P1, enhancement, area: pool

## Dependencies

None. You can start now.

## Summary

The config parses `[[public_inputs]]` bindings but the pool checks assume a fixed order. Make the checks use the declared bindings and record an unsupported reason for bindings they cannot exercise.

## What to do

1. Pass the declared bindings into the pool check configuration.
2. Add a test where the schema omits recipient and expect a specific record.

## Acceptance criteria

- [ ] Reference pool results unchanged
- [ ] Schema without recipient yields an explicit finding or unsupported record

## Likely files

- `crates/checks/src/pool.rs`
- `crates/core/src/config.rs`

## Do not

- Keep today's behaviour when no schema is given.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I042 '[ZKS-I042] Make binding checks consult the declared public-input schema' 'difficulty: Medium,Priority: P1,enhancement,area: pool' 'M3 CLI and configuration' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I043  
**Milestone:** M3 CLI and configuration  
**Requirements:** FR-02  
**Labels:** difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I036}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I039}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Document each key, default, bound and error with examples. Wait for the target and fixture sections to land so the page is accurate.

## What to do

1. List keys from `crates/core/src/config.rs`.
2. Add a docs test that the example config in the page parses.

## Acceptance criteria

- [ ] Every key documented
- [ ] Example config parses in a test

## Likely files

- `docs/CONFIG.md`
- `crates/core/tests/docs.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I043 '[ZKS-I043] Write docs/CONFIG.md describing every configuration key' 'difficulty: Easy,Priority: P2,documentation,good first issue,help-wanted' 'M3 CLI and configuration' ZKS-I036,ZKS-I039 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I044  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-19  
**Labels:** difficulty: Easy, Priority: P1, documentation, reproducibility, area: soroban, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

No Wasm build was possible in the original environment. Document how to install the `wasm32v1-none` target and the Stellar CLI, with versions.

## What to do

1. Write steps for rustup and the Stellar CLI.
2. State exact tool versions verified.

## Acceptance criteria

- [ ] Steps work on a clean machine (say which)
- [ ] Linked from docs/HARNESS.md

## Likely files

- `docs/HARNESS.md`
- `docs/WASM.md`

## Do not

- Only document what you ran.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I044 '[ZKS-I044] Document the Wasm toolchain setup' 'difficulty: Easy,Priority: P1,documentation,reproducibility,area: soroban,good first issue,help-wanted' 'M4 Wasm targets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I045  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-19  
**Labels:** difficulty: Medium, Priority: P1, feature, area: soroban

## Dependencies

- **Blocked by {{ZKS-I044}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Build the reference verifier, reference pool and corpus contracts to Wasm reproducibly.

## What to do

1. Script must be idempotent and print tool versions.
2. Output goes to `target/wasm/`.

## Acceptance criteria

- [ ] Script produces .wasm files
- [ ] Running twice gives byte-identical output (or the difference is documented)

## Likely files

- `scripts/build_wasm.sh`

## Do not

- Do not change any contract source.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I045 '[ZKS-I045] Add scripts/build_wasm.sh for the reference and corpus contracts' 'difficulty: Medium,Priority: P1,feature,area: soroban' 'M4 Wasm targets' ZKS-I044 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I046  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-19, FR-20  
**Labels:** difficulty: Medium, Priority: P1, feature, area: soroban, area: checks

## Dependencies

- **Blocked by {{ZKS-I045}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Allow targets to register a contract from Wasm bytes. Keep the native constructor.

## What to do

1. Add a second constructor taking Wasm bytes and constructor arguments.
2. Reject empty or oversize input with a typed error.

## Acceptance criteria

- [ ] The reference verifier campaign runs on Wasm
- [ ] Native path unchanged

## Likely files

- `crates/checks/src/target.rs`

## Do not

- No behaviour change for existing callers.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I046 '[ZKS-I046] Create SorobanContractTarget from Wasm bytes' 'difficulty: Medium,Priority: P1,feature,area: soroban,area: checks' 'M4 Wasm targets' ZKS-I045 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I047  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-19  
**Labels:** difficulty: Medium, Priority: P1, testing, regression, area: soroban, security: false-positive

## Dependencies

- **Blocked by {{ZKS-I046}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Run the verifier campaign on both builds of the reference verifier and a few corpus verifiers and compare rule IDs.

## What to do

1. Add a test that skips with a clear message when Wasm files are missing.

## Acceptance criteria

- [ ] Findings match for the chosen cases
- [ ] Any difference is documented as an issue

## Likely files

- `crates/checks/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I047 '[ZKS-I047] Test that native and Wasm runs give the same findings' 'difficulty: Medium,Priority: P1,testing,regression,area: soroban,security: false-positive' 'M4 Wasm targets' ZKS-I046 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I048  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-19  
**Labels:** difficulty: Medium, Priority: P1, feature, area: soroban, area: pool

## Dependencies

- **Blocked by {{ZKS-I046}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Same as the verifier issue, for the pool and its payout hook.

## What to do

1. Add a Wasm constructor path; keep the native one.

## Acceptance criteria

- [ ] Pool checks run on Wasm builds of the reference pool
- [ ] Native path unchanged

## Likely files

- `crates/checks/src/soroban_pool.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I048 '[ZKS-I048] Create SorobanPoolTarget from Wasm bytes' 'difficulty: Medium,Priority: P1,feature,area: soroban,area: pool' 'M4 Wasm targets' ZKS-I046 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I049  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-05  
**Labels:** difficulty: Medium, Priority: P1, testing, regression, area: soroban, security: false-positive

## Dependencies

- **Blocked by {{ZKS-I046}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Native mode needed diagnostic events and panic messages to tell a Rust panic from a host trap. Wasm traps surface differently (`WasmVm` errors).

## What to do

1. Write tests with a contract that panics and one that triggers a host crypto error, built to Wasm.
2. Adjust `classify_error` only if tests show misclassification.

## Acceptance criteria

- [ ] Both cases classified correctly on Wasm
- [ ] No change to native classification

## Likely files

- `crates/checks/src/target.rs`
- `crates/checks/tests/`

## Do not

- A change here can create false positives; keep every existing test green.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I049 '[ZKS-I049] Verify panic versus host-trap classification on Wasm' 'difficulty: Medium,Priority: P1,testing,regression,area: soroban,security: false-positive' 'M4 Wasm targets' ZKS-I046 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I050  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-19, FR-20  
**Labels:** difficulty: Medium, Priority: P1, feature, benchmark, area: soroban

## Dependencies

- **Blocked by {{ZKS-I046}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I048}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Native measurements omit VM costs. With Wasm targets, report Wasm figures and adjust the caveat text accordingly.

## What to do

1. Add a mode flag to the budget checks.
2. Update `MEASUREMENT_CAVEAT` only when Wasm is used.

## Acceptance criteria

- [ ] Wasm figures exceed native for the same operation (record both)
- [ ] Caveat text matches the mode

## Likely files

- `crates/checks/src/budget.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.
- Report only measured numbers with method, machine and versions. Do not extrapolate.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I050 '[ZKS-I050] Measure budgets on Wasm and update the caveat' 'difficulty: Medium,Priority: P1,feature,benchmark,area: soroban' 'M4 Wasm targets' ZKS-I046,ZKS-I048 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I051  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-19  
**Labels:** difficulty: Easy, Priority: P2, benchmark, documentation

## Dependencies

- **Blocked by {{ZKS-I050}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Publish the measured numbers with method, machine and versions.

## What to do

1. Add a table to `docs/STATUS.md` or a new `docs/BENCHMARKS.md`.

## Acceptance criteria

- [ ] Numbers reproducible with a documented command

## Likely files

- `docs/BENCHMARKS.md`

## Do not

- No extrapolated or estimated numbers.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Report only measured numbers with method, machine and versions. Do not extrapolate.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I051 '[ZKS-I051] Record native versus Wasm resource numbers in the docs' 'difficulty: Easy,Priority: P2,benchmark,documentation' 'M4 Wasm targets' ZKS-I050 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I052  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-26  
**Labels:** difficulty: Hard, Priority: P2, testing, area: corpus, area: soroban

## Dependencies

- **Blocked by {{ZKS-I048}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I047}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Check that all 20 vulnerable cases are still detected and fixed variants stay clean when contracts run as Wasm.

## What to do

1. Add a Wasm mode to the corpus runner.
2. Document any case that behaves differently.

## Acceptance criteria

- [ ] Summary passes in both modes or differences are filed as issues

## Likely files

- `corpus/src/runner.rs`
- `corpus/tests/summary.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I052 '[ZKS-I052] Run the corpus summary against Wasm builds' 'difficulty: Hard,Priority: P2,testing,area: corpus,area: soroban' 'M4 Wasm targets' ZKS-I048,ZKS-I047 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I053  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-29, FR-04  
**Labels:** difficulty: Hard, Priority: P1, feature, area: cli, area: verifier

## Dependencies

- **Blocked by {{ZKS-I035}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I046}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I040}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Let `zk-sentinel check` run the verifier campaign on a user's Wasm contract using the config and a fixture file.

## What to do

1. Add flags for the fixture and wasm path overrides.
2. Return exit code 2 with a clear message for missing files.
3. Add an end-to-end test using the reference verifier Wasm.

## Acceptance criteria

- [ ] Campaign runs without writing Rust
- [ ] Errors are located and typed

## Likely files

- `crates/cli/src/lib.rs`
- `crates/cli/tests/cli.rs`

## Do not

- Keep the static-only behaviour when no target is configured.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I053 '[ZKS-I053] CLI: build the verifier target from the configuration and a Wasm file' 'difficulty: Hard,Priority: P1,feature,area: cli,area: verifier' 'M4 Wasm targets' ZKS-I035,ZKS-I046,ZKS-I040 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I054  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-29  
**Labels:** difficulty: Hard, Priority: P1, feature, area: cli, area: pool

## Dependencies

- **Blocked by {{ZKS-I036}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I048}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I053}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Same for pool checks, including the optional payout failure hook.

## What to do

1. Build the proof factory from the fixture's circuit description or reject clearly if absent.

## Acceptance criteria

- [ ] Pool checks run from the CLI on the reference pool Wasm

## Likely files

- `crates/cli/src/lib.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I054 '[ZKS-I054] CLI: build the pool target from the configuration and a Wasm file' 'difficulty: Hard,Priority: P1,feature,area: cli,area: pool' 'M4 Wasm targets' ZKS-I036,ZKS-I048,ZKS-I053 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I055  
**Milestone:** M4 Wasm targets  
**Requirements:** FR-25  
**Labels:** difficulty: Easy, Priority: P1, enhancement, area: cli, area: reporting

## Dependencies

- **Blocked by {{ZKS-I053}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

The report always lists runtime campaigns as skipped. When a target runs, the record must say what ran.

## What to do

1. Only add the skipped record when no runtime target was used.

## Acceptance criteria

- [ ] Reports with a runtime target contain no skipped runtime-campaigns record
- [ ] Reports without one still do

## Likely files

- `crates/cli/src/lib.rs`
- `crates/cli/tests/cli.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I055 '[ZKS-I055] CLI: replace the '"'"'runtime campaigns skipped'"'"' record when a target is given' 'difficulty: Easy,Priority: P1,enhancement,area: cli,area: reporting' 'M4 Wasm targets' ZKS-I053 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I056  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

None. You can start now.

## Summary

Read yugocabrio/rs-soroban-ultrahonk at a pinned tag and the Noir and bb versions it targets; record the license.

## What to do

1. Pin a tag or commit.
2. List the Noir, nargo and bb versions it expects.
3. Record the license and whether it can be a dev-dependency.
4. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I056 '[ZKS-I056] Research: UltraHonk verifier source, tag, license and tool versions' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M5 UltraHonk backend' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I057  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I056}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Document the exact proof byte layout, field and curve, and fixed or variable sizes.

## What to do

1. Cite files and line ranges from the pinned tag.
2. Mark each fact High, Medium or Low confidence.
3. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I057 '[ZKS-I057] Research: UltraHonk proof layout and sizes' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M5 UltraHonk backend' ZKS-I056 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I058  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I056}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Document how public inputs are ordered and encoded, and what the verifier does with non-canonical values.

## What to do

1. Cite source and tests.
2. Note the scalar field modulus.
3. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I058 '[ZKS-I058] Research: UltraHonk public-input order and canonical encoding' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M5 UltraHonk backend' ZKS-I056 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I059  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I056}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Document the verifying key layout and define a canonical byte form for fingerprinting.

## What to do

1. Propose a fingerprint domain tag in the style of the Groth16 one.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I059 '[ZKS-I059] Research: UltraHonk verification key layout and canonical form' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M5 UltraHonk backend' ZKS-I056 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I060  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P2, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I056}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

List the host functions used and the protocol version needed; note budget implications.

## What to do

1. Cite CAPs or implementation; do not estimate costs without measuring.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I060 '[ZKS-I060] Research: protocol host functions and cost of UltraHonk verification' 'difficulty: Medium,Priority: P2,research,area: verifier,area: cryptography,help-wanted' 'M5 UltraHonk backend' ZKS-I056 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I061  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I056}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Find pinned nargo and bb versions and commands that produce a small deterministic test proof, or identify a public upstream vector with its license.

## What to do

1. Record commands, versions and hashes of outputs.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence for every fact
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I061 '[ZKS-I061] Research: reproducible generation of UltraHonk test proofs' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M5 UltraHonk backend' ZKS-I056 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I062  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03  
**Labels:** difficulty: Easy, Priority: P2, feature, area: verifier, good first issue

## Dependencies

- **Blocked by {{ZKS-I056}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add an empty adapter crate wired into the workspace whose capabilities are all reported as unsupported.

## What to do

1. Add the crate and register it in the workspace.
2. Implement `ProofAdapter` returning explicit unsupported results.
3. Add one test asserting that nothing is silently skipped.

## Acceptance criteria

- [ ] Workspace builds
- [ ] All mutation kinds are returned as unsupported

## Likely files

- `adapters/ultrahonk/`
- `Cargo.toml`

## Do not

- No parsing logic yet.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I062 '[ZKS-I062] Create the adapters/ultrahonk crate skeleton' 'difficulty: Easy,Priority: P2,feature,area: verifier,good first issue' 'M5 UltraHonk backend' ZKS-I056 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I063  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-03, FR-05  
**Labels:** difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography

## Dependencies

- **Blocked by {{ZKS-I057}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I062}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Implement the layout and strict validation using only facts recorded in the ledger.

## What to do

1. Add positive, negative, boundary and hostile-input tests.

## Acceptance criteria

- [ ] Real fixture validates
- [ ] Malformed inputs return errors, never panics

## Likely files

- `adapters/ultrahonk/src/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I063 '[ZKS-I063] UltraHonk: proof layout and encoding validation' 'difficulty: Medium,Priority: P2,feature,area: verifier,area: cryptography' 'M5 UltraHonk backend' ZKS-I057,ZKS-I062 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I064  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-06  
**Labels:** difficulty: Easy, Priority: P2, feature, area: verifier, area: cryptography

## Dependencies

- **Blocked by {{ZKS-I058}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I062}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Expose the modulus and element size so public-input mutations can run.

## What to do

1. Add known-answer tests for the modulus.

## Acceptance criteria

- [ ] Modulus matches the research ledger
- [ ] Planners produce boundary mutations

## Likely files

- `adapters/ultrahonk/src/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I064 '[ZKS-I064] UltraHonk: scalar modulus and public-input size' 'difficulty: Easy,Priority: P2,feature,area: verifier,area: cryptography' 'M5 UltraHonk backend' ZKS-I058,ZKS-I062 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I065  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-05  
**Labels:** difficulty: Medium, Priority: P2, feature, area: verifier, area: fuzzing

## Dependencies

- **Blocked by {{ZKS-I063}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Support mutations that are meaningful for the format (bit flips, truncation, extension) and return the rest as unsupported with reasons.

## What to do

1. Do not apply a generic byte mutation where the format makes it meaningless.

## Acceptance criteria

- [ ] Each unsupported kind has a reason
- [ ] Determinism test passes

## Likely files

- `adapters/ultrahonk/src/`

## Do not

- Never skip a mutation silently.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I065 '[ZKS-I065] UltraHonk: supported mutations and the explicit unsupported list' 'difficulty: Medium,Priority: P2,feature,area: verifier,area: fuzzing' 'M5 UltraHonk backend' ZKS-I063 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I066  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-15  
**Labels:** difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography

## Dependencies

- **Blocked by {{ZKS-I059}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I062}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Parse the key strictly and implement the fingerprint from the research.

## What to do

1. Add known-answer tests for the fingerprint.

## Acceptance criteria

- [ ] Fingerprint is deterministic
- [ ] Malformed keys return errors

## Likely files

- `adapters/ultrahonk/src/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I066 '[ZKS-I066] UltraHonk: key parsing and fingerprint' 'difficulty: Medium,Priority: P2,feature,area: verifier,area: cryptography' 'M5 UltraHonk backend' ZKS-I059,ZKS-I062 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I067  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-04  
**Labels:** difficulty: Hard, Priority: P2, reproducibility, area: verifier

## Dependencies

- **Blocked by {{ZKS-I061}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I062}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a script that generates the valid proof and key with pinned tool versions and prints their hashes.

## What to do

1. Script must fail loudly if tool versions differ.

## Acceptance criteria

- [ ] Two runs give identical hashes (or differences are explained)

## Likely files

- `scripts/`
- `adapters/ultrahonk/`

## Do not

- The script must not download anything unpinned.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I067 '[ZKS-I067] UltraHonk: reproducible fixture generation script' 'difficulty: Hard,Priority: P2,reproducibility,area: verifier' 'M5 UltraHonk backend' ZKS-I061,ZKS-I062 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I068  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-04  
**Labels:** difficulty: Medium, Priority: P2, testing, area: verifier

## Dependencies

- **Blocked by {{ZKS-I067}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Store the fixture as data with tool versions, circuit hash and license.

## What to do

1. Add a loader test that checks the metadata fields.

## Acceptance criteria

- [ ] Fixture and metadata committed
- [ ] No secrets

## Likely files

- `adapters/ultrahonk/tests/data/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I068 '[ZKS-I068] UltraHonk: commit the fixture with provenance metadata' 'difficulty: Medium,Priority: P2,testing,area: verifier' 'M5 UltraHonk backend' ZKS-I067 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I069  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-04  
**Labels:** difficulty: Hard, Priority: P2, feature, area: soroban, area: verifier

## Dependencies

- **Blocked by {{ZKS-I060}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I068}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Use the upstream verifier as a dev-dependency (license permitting) and expose it as a target.

## What to do

1. Pin the exact version in `Cargo.lock`.

## Acceptance criteria

- [ ] Target built in tests
- [ ] License recorded

## Likely files

- `adapters/ultrahonk/`
- `crates/checks/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I069 '[ZKS-I069] UltraHonk: register the upstream verifier in the test environment' 'difficulty: Hard,Priority: P2,feature,area: soroban,area: verifier' 'M5 UltraHonk backend' ZKS-I060,ZKS-I068 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I070  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-04  
**Labels:** difficulty: Medium, Priority: P2, testing, area: verifier, area: soroban

## Dependencies

- **Blocked by {{ZKS-I069}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I063}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Assert the valid fixture is accepted through real Soroban invocation before any mutation.

## What to do

1. A reject-all stub must fail this test.

## Acceptance criteria

- [ ] Valid proof accepted
- [ ] Rejecting target produces only a baseline finding

## Likely files

- `adapters/ultrahonk/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I070 '[ZKS-I070] UltraHonk: valid-proof baseline through Soroban' 'difficulty: Medium,Priority: P2,testing,area: verifier,area: soroban' 'M5 UltraHonk backend' ZKS-I069,ZKS-I063 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I071  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-05, FR-06  
**Labels:** difficulty: Medium, Priority: P2, testing, area: verifier, area: fuzzing

## Dependencies

- **Blocked by {{ZKS-I070}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I065}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Run the campaign against the upstream verifier and assert it reports no findings, and that an accept-all stub is detected.

## What to do

1. Record any unsupported mutation kinds in the output.

## Acceptance criteria

- [ ] No findings on the real verifier
- [ ] Accept-all stub detected

## Likely files

- `adapters/ultrahonk/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I071 '[ZKS-I071] UltraHonk: mutation campaign sanity test' 'difficulty: Medium,Priority: P2,testing,area: verifier,area: fuzzing' 'M5 UltraHonk backend' ZKS-I070,ZKS-I065 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I072  
**Milestone:** M5 UltraHonk backend  
**Requirements:** FR-29  
**Labels:** difficulty: Easy, Priority: P2, feature, area: cli

## Dependencies

- **Blocked by {{ZKS-I063}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Remove the 'no adapter' unsupported record for `backend = "ultrahonk"` where the adapter now exists.

## What to do

1. Update the CLI adapter selection and its tests.

## Acceptance criteria

- [ ] ultrahonk config runs the available checks
- [ ] Missing features stay reported as unsupported

## Likely files

- `crates/cli/src/lib.rs`
- `crates/cli/tests/cli.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I072 '[ZKS-I072] CLI: select the UltraHonk adapter from the configuration' 'difficulty: Easy,Priority: P2,feature,area: cli' 'M5 UltraHonk backend' ZKS-I063 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I073  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

None. You can start now.

## Summary

Read NethermindEth/stellar-risc0-verifier at a pinned tag; record license and compatibility.

## What to do

1. Pin a tag or commit.
2. Record the license.
3. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I073 '[ZKS-I073] Research: RISC Zero Groth16 verifier source, tag and license' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M6 RISC Zero backend' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I074  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I073}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Document encodings, sizes and canonical forms.

## What to do

1. Cite files and tests.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I074 '[ZKS-I074] Research: RISC Zero seal, journal and image ID formats' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M6 RISC Zero backend' ZKS-I073 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I075  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I073}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Document how the claim and control values become public inputs.

## What to do

1. Cite source; mark confidence.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I075 '[ZKS-I075] Research: claim digest, control root and public inputs' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M6 RISC Zero backend' ZKS-I073 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I076  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, research, area: verifier, area: cryptography, help-wanted

## Dependencies

- **Blocked by {{ZKS-I073}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Find pinned tool versions and commands for a small deterministic receipt, or a licensed public vector.

## What to do

1. Record versions and output hashes.
2. Add the result to `docs/RESEARCH_LEDGER.md`; change no code.

## Acceptance criteria

- [ ] Ledger section with source, version or commit, access date, claim and confidence
- [ ] Open questions listed

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only: no code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I076 '[ZKS-I076] Research: reproducible generation of RISC Zero test receipts' 'difficulty: Medium,Priority: P1,research,area: verifier,area: cryptography,help-wanted' 'M6 RISC Zero backend' ZKS-I073 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I077  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-03  
**Labels:** difficulty: Easy, Priority: P2, feature, area: verifier, good first issue

## Dependencies

- **Blocked by {{ZKS-I073}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Empty adapter crate returning explicit unsupported results.

## What to do

1. Same pattern as the UltraHonk skeleton.

## Acceptance criteria

- [ ] Workspace builds
- [ ] Nothing skipped silently

## Likely files

- `adapters/risc0-groth16/`
- `Cargo.toml`

## Do not

- No parsing logic yet.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I077 '[ZKS-I077] Create the adapters/risc0-groth16 crate skeleton' 'difficulty: Easy,Priority: P2,feature,area: verifier,good first issue' 'M6 RISC Zero backend' ZKS-I073 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I078  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-03, FR-05  
**Labels:** difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography

## Dependencies

- **Blocked by {{ZKS-I074}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I077}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Implement strict validation from ledger facts; reuse BN254 helpers where encodings match.

## What to do

1. Positive, negative, boundary and hostile-input tests.

## Acceptance criteria

- [ ] Real receipt validates
- [ ] Malformed input returns errors

## Likely files

- `adapters/risc0-groth16/src/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I078 '[ZKS-I078] RISC Zero: seal layout and encoding validation' 'difficulty: Medium,Priority: P2,feature,area: verifier,area: cryptography' 'M6 RISC Zero backend' ZKS-I074,ZKS-I077 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I079  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-06  
**Labels:** difficulty: Medium, Priority: P2, feature, area: verifier, area: cryptography

## Dependencies

- **Blocked by {{ZKS-I075}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I077}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Expose the input encoding and modulus so input mutations can run.

## What to do

1. Known-answer tests.

## Acceptance criteria

- [ ] Matches the ledger
- [ ] Planners produce mutations

## Likely files

- `adapters/risc0-groth16/src/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I079 '[ZKS-I079] RISC Zero: public inputs (claim) encoding and size' 'difficulty: Medium,Priority: P2,feature,area: verifier,area: cryptography' 'M6 RISC Zero backend' ZKS-I075,ZKS-I077 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I080  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-05  
**Labels:** difficulty: Medium, Priority: P2, feature, area: verifier, area: fuzzing

## Dependencies

- **Blocked by {{ZKS-I078}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Only meaningful mutations; everything else unsupported with a reason.

## What to do

1. Determinism test.

## Acceptance criteria

- [ ] Each unsupported kind has a reason

## Likely files

- `adapters/risc0-groth16/src/`

## Do not

- Never skip a mutation silently.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I080 '[ZKS-I080] RISC Zero: supported mutations and the explicit unsupported list' 'difficulty: Medium,Priority: P2,feature,area: verifier,area: fuzzing' 'M6 RISC Zero backend' ZKS-I078 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I081  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-04  
**Labels:** difficulty: Hard, Priority: P2, reproducibility, area: verifier

## Dependencies

- **Blocked by {{ZKS-I076}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I077}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Generate or import a valid receipt with pinned versions; commit it as data with provenance and license.

## What to do

1. Script fails if versions differ.

## Acceptance criteria

- [ ] Fixture and metadata committed

## Likely files

- `scripts/`
- `adapters/risc0-groth16/tests/data/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I081 '[ZKS-I081] RISC Zero: reproducible fixture and provenance' 'difficulty: Hard,Priority: P2,reproducibility,area: verifier' 'M6 RISC Zero backend' ZKS-I076,ZKS-I077 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I082  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-04  
**Labels:** difficulty: Hard, Priority: P2, feature, area: soroban, area: verifier

## Dependencies

- **Blocked by {{ZKS-I073}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I081}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Use the upstream verifier as a dev-dependency and expose it as a target.

## What to do

1. Pin the exact version.

## Acceptance criteria

- [ ] Target works in tests
- [ ] License recorded

## Likely files

- `adapters/risc0-groth16/`
- `crates/checks/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I082 '[ZKS-I082] RISC Zero: register the upstream verifier in the test environment' 'difficulty: Hard,Priority: P2,feature,area: soroban,area: verifier' 'M6 RISC Zero backend' ZKS-I073,ZKS-I081 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I083  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-04  
**Labels:** difficulty: Medium, Priority: P2, testing, area: verifier, area: soroban

## Dependencies

- **Blocked by {{ZKS-I082}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I078}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Assert acceptance of the valid receipt before any mutation.

## What to do

1. A reject-all stub must fail this test.

## Acceptance criteria

- [ ] Valid receipt accepted

## Likely files

- `adapters/risc0-groth16/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I083 '[ZKS-I083] RISC Zero: valid-receipt baseline through Soroban' 'difficulty: Medium,Priority: P2,testing,area: verifier,area: soroban' 'M6 RISC Zero backend' ZKS-I082,ZKS-I078 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I084  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-05, FR-06  
**Labels:** difficulty: Medium, Priority: P2, testing, area: verifier, area: fuzzing

## Dependencies

- **Blocked by {{ZKS-I083}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I080}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I079}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

No findings on the real verifier; accept-all stub detected.

## What to do

1. Record unsupported kinds.

## Acceptance criteria

- [ ] Expected results

## Likely files

- `adapters/risc0-groth16/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I084 '[ZKS-I084] RISC Zero: mutation campaign sanity test' 'difficulty: Medium,Priority: P2,testing,area: verifier,area: fuzzing' 'M6 RISC Zero backend' ZKS-I083,ZKS-I080,ZKS-I079 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I085  
**Milestone:** M6 RISC Zero backend  
**Requirements:** FR-29  
**Labels:** difficulty: Easy, Priority: P2, feature, area: cli

## Dependencies

- **Blocked by {{ZKS-I078}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Remove the 'no adapter' record for `risc0-groth16` where the adapter now exists.

## What to do

1. Update selection and tests.

## Acceptance criteria

- [ ] Config runs available checks

## Likely files

- `crates/cli/src/lib.rs`
- `crates/cli/tests/cli.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I085 '[ZKS-I085] CLI: select the RISC Zero adapter from the configuration' 'difficulty: Easy,Priority: P2,feature,area: cli' 'M6 RISC Zero backend' ZKS-I078 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I086  
**Milestone:** M7 Conformance and coverage  
**Requirements:** FR-03  
**Labels:** difficulty: Medium, Priority: P1, refactor, testing, area: checks

## Dependencies

None. You can start now.

## Summary

The Groth16 campaign tests check properties any backend should satisfy. Extract them into one function taking an adapter, a target and a fixture.

## What to do

1. Create the function in `crates/checks/tests/support/` or a public `conformance` module.
2. Keep all existing tests passing and unchanged in meaning.

## Acceptance criteria

- [ ] Groth16 tests call the shared function
- [ ] No test is weakened

## Likely files

- `crates/checks/`

## Do not

- Do not weaken or delete any existing assertion.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I086 '[ZKS-I086] Extract a reusable verifier conformance function' 'difficulty: Medium,Priority: P1,refactor,testing,area: checks' 'M7 Conformance and coverage' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I087  
**Milestone:** M7 Conformance and coverage  
**Requirements:** FR-03  
**Labels:** difficulty: Easy, Priority: P1, testing, area: groth16, good first issue

## Dependencies

- **Blocked by {{ZKS-I086}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Wire Groth16 into the shared function.

## What to do

1. One test per property, named after the property.

## Acceptance criteria

- [ ] All properties pass

## Likely files

- `crates/checks/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I087 '[ZKS-I087] Run the conformance function for Groth16' 'difficulty: Easy,Priority: P1,testing,area: groth16,good first issue' 'M7 Conformance and coverage' ZKS-I086 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I088  
**Milestone:** M7 Conformance and coverage  
**Requirements:** FR-03, FR-25  
**Labels:** difficulty: Easy, Priority: P1, testing, area: checks, security: false-negative, good first issue

## Dependencies

- **Blocked by {{ZKS-I086}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a conformance property: an adapter that cannot support a check must yield an unsupported record.

## What to do

1. Use a stub adapter with no scalar modulus.

## Acceptance criteria

- [ ] Property passes for Groth16 and the stub

## Likely files

- `crates/checks/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I088 '[ZKS-I088] Conformance: assert that unsupported checks are reported, never hidden' 'difficulty: Easy,Priority: P1,testing,area: checks,security: false-negative,good first issue' 'M7 Conformance and coverage' ZKS-I086 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I089  
**Milestone:** M7 Conformance and coverage  
**Requirements:** FR-03  
**Labels:** difficulty: Easy, Priority: P2, testing, area: verifier

## Dependencies

- **Blocked by {{ZKS-I086}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I071}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Plug the UltraHonk adapter into the suite.

## What to do

1. One line of wiring plus any documented exceptions.

## Acceptance criteria

- [ ] Suite passes

## Likely files

- `crates/checks/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I089 '[ZKS-I089] Conformance: UltraHonk' 'difficulty: Easy,Priority: P2,testing,area: verifier' 'M7 Conformance and coverage' ZKS-I086,ZKS-I071 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I090  
**Milestone:** M7 Conformance and coverage  
**Requirements:** FR-03  
**Labels:** difficulty: Easy, Priority: P2, testing, area: verifier

## Dependencies

- **Blocked by {{ZKS-I086}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I084}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Plug the RISC Zero adapter into the suite.

## What to do

1. Wiring plus documented exceptions.

## Acceptance criteria

- [ ] Suite passes

## Likely files

- `crates/checks/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I090 '[ZKS-I090] Conformance: RISC Zero' 'difficulty: Easy,Priority: P2,testing,area: verifier' 'M7 Conformance and coverage' ZKS-I086,ZKS-I084 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I091  
**Milestone:** M7 Conformance and coverage  
**Requirements:** NFR-11  
**Labels:** difficulty: Medium, Priority: P2, coverage, reproducibility, area: ci

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add instructions and a script using `cargo-llvm-cov` (or equivalent) so coverage is measured the same way by everyone.

## What to do

1. Pin the tool version.
2. Do not add a coverage badge.

## Acceptance criteria

- [ ] Script prints per-crate coverage
- [ ] Documented in CONTRIBUTING.md

## Likely files

- `scripts/coverage.sh`
- `CONTRIBUTING.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I091 '[ZKS-I091] Document and script line-coverage measurement' 'difficulty: Medium,Priority: P2,coverage,reproducibility,area: ci' 'M7 Conformance and coverage' ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I092  
**Milestone:** M7 Conformance and coverage  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P2, coverage, documentation

## Dependencies

- **Blocked by {{ZKS-I091}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Publish the first numbers with method and date.

## What to do

1. Add a table to `docs/STATUS.md`.

## Acceptance criteria

- [ ] Numbers reproducible with the script

## Likely files

- `docs/STATUS.md`

## Do not

- Report measured numbers only.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I092 '[ZKS-I092] Record the baseline coverage per crate' 'difficulty: Easy,Priority: P2,coverage,documentation' 'M7 Conformance and coverage' ZKS-I091 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I093  
**Milestone:** M7 Conformance and coverage  
**Requirements:** FR-22  
**Labels:** difficulty: Medium, Priority: P2, coverage, testing, area: static-analysis

## Dependencies

- **Blocked by {{ZKS-I092}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Find uncovered branches in `crates/lint` and add tests; no production changes except bug fixes found by the new tests.

## What to do

1. List uncovered lines in the PR.

## Acceptance criteria

- [ ] Coverage increases
- [ ] Every new test asserts behaviour

## Likely files

- `crates/lint/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I093 '[ZKS-I093] Add tests for the least-covered paths in the lint crate' 'difficulty: Medium,Priority: P2,coverage,testing,area: static-analysis' 'M7 Conformance and coverage' ZKS-I092 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I094  
**Milestone:** M7 Conformance and coverage  
**Requirements:** FR-05  
**Labels:** difficulty: Medium, Priority: P2, coverage, testing, area: checks

## Dependencies

- **Blocked by {{ZKS-I092}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Same for `crates/checks`.

## What to do

1. List uncovered lines in the PR.

## Acceptance criteria

- [ ] Coverage increases

## Likely files

- `crates/checks/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I094 '[ZKS-I094] Add tests for the least-covered paths in the checks crate' 'difficulty: Medium,Priority: P2,coverage,testing,area: checks' 'M7 Conformance and coverage' ZKS-I092 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I095  
**Milestone:** M8 Check gaps  
**Requirements:** FR-16  
**Labels:** difficulty: Medium, Priority: P1, feature, area: groth16, area: cryptography

## Dependencies

None. You can start now.

## Summary

Add a circuit shape whose public inputs include a chain id and a contract id, bound by constraints, for testing replay across contexts.

## What to do

1. Extend `CircuitShape` without changing existing shapes.
2. Add valid-proof and verification tests.

## Acceptance criteria

- [ ] Existing shapes and tests unchanged
- [ ] New shape verifies natively

## Likely files

- `adapters/groth16-bn254/src/prover.rs`
- `adapters/groth16-bn254/tests/adapter.rs`

## Do not

- This is a test circuit, not a real one; say so in the PR.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I095 '[ZKS-I095] Toy prover: circuit shape with chain and contract identifier inputs' 'difficulty: Medium,Priority: P1,feature,area: groth16,area: cryptography' 'M8 Check gaps' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I096  
**Milestone:** M8 Check gaps  
**Requirements:** FR-16  
**Labels:** difficulty: Medium, Priority: P1, refactor, area: pool

## Dependencies

- **Blocked by {{ZKS-I095}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Extend the factory interface so proofs can be generated for a chosen chain and contract id, with defaults that keep existing behaviour.

## What to do

1. Add an optional context parameter or a builder; update callers mechanically.

## Acceptance criteria

- [ ] All existing tests pass unchanged
- [ ] New context path tested

## Likely files

- `crates/checks/src/pool.rs`
- `corpus/src/factory.rs`

## Do not

- No behaviour change when no context is supplied.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I096 '[ZKS-I096] ProofFactory carries chain and contract context' 'difficulty: Medium,Priority: P1,refactor,area: pool' 'M8 Check gaps' ZKS-I095 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I097  
**Milestone:** M8 Check gaps  
**Requirements:** FR-16  
**Labels:** difficulty: Medium, Priority: P1, feature, area: pool, security: false-negative

## Dependencies

- **Blocked by {{ZKS-I096}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I042}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Replay a valid withdrawal under a different chain id and require rejection. Record unsupported when the schema declares no chain id.

## What to do

1. Replace the unsupported record with a real check when the schema declares `chain_id`.

## Acceptance criteria

- [ ] Rejected on the reference pool
- [ ] Detected on a flawed fake
- [ ] Unsupported record remains when undeclared

## Likely files

- `crates/checks/src/pool.rs`
- `crates/checks/tests/pool.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I097 '[ZKS-I097] Check chain identifier binding' 'difficulty: Medium,Priority: P1,feature,area: pool,security: false-negative' 'M8 Check gaps' ZKS-I096,ZKS-I042 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I098  
**Milestone:** M8 Check gaps  
**Requirements:** FR-16  
**Labels:** difficulty: Medium, Priority: P1, feature, area: pool, security: false-negative

## Dependencies

- **Blocked by {{ZKS-I096}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I042}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Same for the contract id.

## What to do

1. Mirror the chain-id check.

## Acceptance criteria

- [ ] Same acceptance as the chain-id check

## Likely files

- `crates/checks/src/pool.rs`
- `crates/checks/tests/pool.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I098 '[ZKS-I098] Check contract identifier binding' 'difficulty: Medium,Priority: P1,feature,area: pool,security: false-negative' 'M8 Check gaps' ZKS-I096,ZKS-I042 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I099  
**Milestone:** M8 Check gaps  
**Requirements:** FR-26  
**Labels:** difficulty: Medium, Priority: P2, feature, area: corpus

## Dependencies

- **Blocked by {{ZKS-I097}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add case ZKS-C021 with exploit and kit tests and a fixed variant.

## What to do

1. Follow the corpus contribution steps in CONTRIBUTING.md.

## Acceptance criteria

- [ ] Exploit and kit tests pass
- [ ] Fixed variant has no findings

## Likely files

- `corpus/`

## Do not

- Prefer synthetic cases; no live vulnerabilities.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I099 '[ZKS-I099] Corpus case: pool ignores the chain identifier' 'difficulty: Medium,Priority: P2,feature,area: corpus' 'M8 Check gaps' ZKS-I097 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I100  
**Milestone:** M8 Check gaps  
**Requirements:** FR-26  
**Labels:** difficulty: Medium, Priority: P2, feature, area: corpus

## Dependencies

- **Blocked by {{ZKS-I098}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I099}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add the next case after the chain-id one.

## What to do

1. Same steps.

## Acceptance criteria

- [ ] Exploit and kit tests pass

## Likely files

- `corpus/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I100 '[ZKS-I100] Corpus case: pool ignores the contract identifier' 'difficulty: Medium,Priority: P2,feature,area: corpus' 'M8 Check gaps' ZKS-I098,ZKS-I099 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I101  
**Milestone:** M8 Check gaps  
**Requirements:** FR-14  
**Labels:** difficulty: Easy, Priority: P2, research, documentation, area: pool

## Dependencies

None. You can start now.

## Summary

Define precisely what 'total out never exceeds total in' means for the toy pool and which operations are in scope.

## What to do

1. Write `docs/ACCOUNTING.md` with the model and its limits.

## Acceptance criteria

- [ ] Model reviewed by a maintainer

## Likely files

- `docs/ACCOUNTING.md`

## Do not

- No code changes.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I101 '[ZKS-I101] Write the pool conservation model' 'difficulty: Easy,Priority: P2,research,documentation,area: pool' 'M8 Check gaps' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I102  
**Milestone:** M8 Check gaps  
**Requirements:** FR-14  
**Labels:** difficulty: Hard, Priority: P2, testing, area: pool, security: false-negative

## Dependencies

- **Blocked by {{ZKS-I101}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Seeded, bounded random sequences of deposits and withdrawals against the reference pool, asserting conservation.

## What to do

1. Record the seed in every failure message.
2. Bound sequence length.

## Acceptance criteria

- [ ] Passes on the reference pool
- [ ] Seed reproduces a failure

## Likely files

- `crates/checks/tests/`
- `reference/`

## Do not

- Do not change the reference pool unless a test exposes a real bug (file it separately).
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I102 '[ZKS-I102] Randomized accounting property test' 'difficulty: Hard,Priority: P2,testing,area: pool,security: false-negative' 'M8 Check gaps' ZKS-I101 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I103  
**Milestone:** M8 Check gaps  
**Requirements:** FR-26, FR-14  
**Labels:** difficulty: Medium, Priority: P3, feature, area: corpus

## Dependencies

- **Blocked by {{ZKS-I102}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a flawed pool that violates conservation, detected by the accounting test.

## What to do

1. Add exploit and kit tests.

## Acceptance criteria

- [ ] Detected on vulnerable, clean on fixed

## Likely files

- `corpus/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I103 '[ZKS-I103] Corpus case: pool can pay out more than was deposited' 'difficulty: Medium,Priority: P3,feature,area: corpus' 'M8 Check gaps' ZKS-I102 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I104  
**Milestone:** M8 Check gaps  
**Requirements:** FR-17  
**Labels:** difficulty: Easy, Priority: P2, research, area: static-analysis, security: threat-model

## Dependencies

None. You can start now.

## Summary

List common guardrail patterns in Soroban contracts (timelock, multisig, two-step transfer) and how a syntactic lint could recognise them.

## What to do

1. Cite real contracts or docs; no code changes.

## Acceptance criteria

- [ ] Pattern list with sources and known false-positive risks

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I104 '[ZKS-I104] Research: patterns for upgrade and key-rotation guardrails' 'difficulty: Easy,Priority: P2,research,area: static-analysis,security: threat-model' 'M8 Check gaps' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I105  
**Milestone:** M8 Check gaps  
**Requirements:** FR-17, FR-22  
**Labels:** difficulty: Medium, Priority: P2, feature, area: static-analysis

## Dependencies

- **Blocked by {{ZKS-I104}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Implement the rule from the research as a low-confidence heuristic with a clear manual follow-up.

## What to do

1. Failing and passing samples; zero findings on the reference crate.

## Acceptance criteria

- [ ] Rule documented in the registry and checklist (CL-21)

## Likely files

- `crates/lint/`
- `crates/core/src/checklist.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I105 '[ZKS-I105] Lint: report upgrade and key-change paths without guardrails' 'difficulty: Medium,Priority: P2,feature,area: static-analysis' 'M8 Check gaps' ZKS-I104 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I106  
**Milestone:** M8 Check gaps  
**Requirements:** FR-18  
**Labels:** difficulty: Medium, Priority: P2, research, area: cryptography, security: threat-model

## Dependencies

None. You can start now.

## Summary

FR-18 asks to warn when a verifier accepts a non-zero-knowledge mode where privacy is claimed. Define what that means for Groth16, UltraHonk and RISC Zero.

## What to do

1. Cite upstream docs; list what is detectable from contract code.

## Acceptance criteria

- [ ] Rule proposal or a documented decision that it is not detectable

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I106 '[ZKS-I106] Research: what '"'"'privacy mode'"'"' means per backend (FR-18)' 'difficulty: Medium,Priority: P2,research,area: cryptography,security: threat-model' 'M8 Check gaps' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I107  
**Milestone:** M8 Check gaps  
**Requirements:** FR-26, FR-18  
**Labels:** difficulty: Medium, Priority: P3, research, area: corpus, security: threat-model

## Dependencies

- **Blocked by {{ZKS-I106}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a measurable example or document it as a manual-only checklist case.

## What to do

1. Follow the research outcome.

## Acceptance criteria

- [ ] Either a tested case or a documented manual item

## Likely files

- `corpus/`
- `docs/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I107 '[ZKS-I107] Corpus case or manual entry for a false privacy claim' 'difficulty: Medium,Priority: P3,research,area: corpus,security: threat-model' 'M8 Check gaps' ZKS-I106 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I108  
**Milestone:** M9 Fuzzing  
**Requirements:** FR-08  
**Labels:** difficulty: Medium, Priority: P1, testing, area: fuzzing, help-wanted

## Dependencies

None. You can start now.

## Summary

`init --fuzz` output was only syntax-checked. On a machine with nightly and cargo-fuzz, make a tracked `fuzz/` example that builds against the reference verifier.

## What to do

1. Document the exact nightly version used.
2. Fix the template if it fails to compile and update its test.

## Acceptance criteria

- [ ] `cargo fuzz build` succeeds
- [ ] Template changes covered by the CLI scaffold test

## Likely files

- `fuzz/`
- `crates/cli/src/scaffold.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I108 '[ZKS-I108] Make the cargo-fuzz scaffold build against the reference verifier' 'difficulty: Medium,Priority: P1,testing,area: fuzzing,help-wanted' 'M9 Fuzzing' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I109  
**Milestone:** M9 Fuzzing  
**Requirements:** FR-08  
**Labels:** difficulty: Easy, Priority: P1, testing, area: fuzzing, help-wanted, good first issue

## Dependencies

- **Blocked by {{ZKS-I108}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

FR-08 acceptance requires a run of 60 seconds. Run it and record command, machine and outcome.

## What to do

1. Run `cargo fuzz run verify_proof -- -max_total_time=60`.

## Acceptance criteria

- [ ] Result recorded in docs/STATUS.md

## Likely files

- `docs/STATUS.md`

## Do not

- Do not claim coverage numbers you did not measure.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I109 '[ZKS-I109] Run the fuzz target for 60 seconds and record the result' 'difficulty: Easy,Priority: P1,testing,area: fuzzing,help-wanted,good first issue' 'M9 Fuzzing' ZKS-I108 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I110  
**Milestone:** M9 Fuzzing  
**Requirements:** FR-08  
**Labels:** difficulty: Medium, Priority: P2, feature, area: ci, area: fuzzing

## Dependencies

- **Blocked by {{ZKS-I109}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a nightly scheduled job that runs the fuzz target for a bounded time.

## What to do

1. Use a time limit and a failure artifact of the crashing input only.

## Acceptance criteria

- [ ] Job runs on a schedule
- [ ] Crash input is uploaded when found

## Likely files

- `.github/workflows/`

## Do not

- Never upload secrets or full logs with sensitive content.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I110 '[ZKS-I110] Run a short fuzz job in scheduled CI' 'difficulty: Medium,Priority: P2,feature,area: ci,area: fuzzing' 'M9 Fuzzing' ZKS-I109,ZKS-I013 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I111  
**Milestone:** M9 Fuzzing  
**Requirements:** FR-09  
**Labels:** difficulty: Medium, Priority: P2, feature, area: corpus, area: fuzzing

## Dependencies

None. You can start now.

## Summary

Write the inputs that made vulnerable corpus variants accept a mutation into seed files.

## What to do

1. Add a test-only exporter; seeds go under `fuzz/corpus/` as data.

## Acceptance criteria

- [ ] Seeds are deterministic
- [ ] Files are small and text-only

## Likely files

- `corpus/`
- `fuzz/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I111 '[ZKS-I111] Export accepted-mutation inputs of corpus cases as fuzz seeds' 'difficulty: Medium,Priority: P2,feature,area: corpus,area: fuzzing' 'M9 Fuzzing' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I112  
**Milestone:** M9 Fuzzing  
**Requirements:** FR-09  
**Labels:** difficulty: Medium, Priority: P2, feature, area: fuzzing

## Dependencies

- **Blocked by {{ZKS-I111}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Let `run_fuzz` replay provided seed inputs first, deterministically.

## What to do

1. Add a `seeds` option with bounds on count and size.

## Acceptance criteria

- [ ] A known-bad seed is found on iteration one

## Likely files

- `crates/checks/src/fuzz.rs`
- `crates/checks/tests/fuzz.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I112 '[ZKS-I112] Replay a seed directory before random fuzzing' 'difficulty: Medium,Priority: P2,feature,area: fuzzing' 'M9 Fuzzing' ZKS-I111 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I113  
**Milestone:** M9 Fuzzing  
**Requirements:** FR-08  
**Labels:** difficulty: Medium, Priority: P2, enhancement, area: fuzzing, area: groth16

## Dependencies

None. You can start now.

## Summary

Derive some fuzz cases from the adapter's semantic variants (off-curve, subgroup) instead of random bytes only.

## What to do

1. Keep determinism and size bounds.

## Acceptance criteria

- [ ] Fuzz tests unchanged in meaning
- [ ] New cases appear in statistics

## Likely files

- `crates/checks/src/fuzz.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I113 '[ZKS-I113] Fuzz: use adapter point variants for structure-aware mutations' 'difficulty: Medium,Priority: P2,enhancement,area: fuzzing,area: groth16' 'M9 Fuzzing' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I114  
**Milestone:** M9 Fuzzing  
**Requirements:** FR-08  
**Labels:** difficulty: Easy, Priority: P2, documentation, area: fuzzing, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I109}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Write `docs/FUZZING.md`: in-process fuzzing versus cargo-fuzz, bounds, reproducing a finding from its seed.

## What to do

1. Only document commands that were run.

## Acceptance criteria

- [ ] Page linked from HARNESS.md

## Likely files

- `docs/FUZZING.md`
- `docs/HARNESS.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I114 '[ZKS-I114] Document the fuzzing workflow' 'difficulty: Easy,Priority: P2,documentation,area: fuzzing,good first issue,help-wanted' 'M9 Fuzzing' ZKS-I109 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I115  
**Milestone:** M10 Static analysis  
**Requirements:** FR-22  
**Labels:** difficulty: Easy, Priority: P2, feature, area: static-analysis, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Extend the panic-on-input rule to explicit panic-like macros in contract entrypoints.

## What to do

1. Failing and passing samples.
2. Keep zero findings on the reference crate.

## Acceptance criteria

- [ ] Rule tested
- [ ] Documented in the checklist

## Likely files

- `crates/lint/src/analysis.rs`
- `crates/lint/tests/rules.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I115 '[ZKS-I115] Lint: panic!, unreachable! and todo! reachable from entrypoints' 'difficulty: Easy,Priority: P2,feature,area: static-analysis,good first issue,help-wanted' 'M10 Static analysis' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I116  
**Milestone:** M10 Static analysis  
**Requirements:** FR-22  
**Labels:** difficulty: Medium, Priority: P2, enhancement, area: static-analysis, security: false-negative

## Dependencies

None. You can start now.

## Summary

A dropped verify result inside a macro is not seen today.

## What to do

1. Parse macro token streams as expressions where possible.
2. Bound recursion.

## Acceptance criteria

- [ ] New failing sample flagged
- [ ] No false positives on the reference crate

## Likely files

- `crates/lint/src/analysis.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I116 '[ZKS-I116] Lint: analyse expressions inside macro bodies' 'difficulty: Medium,Priority: P2,enhancement,area: static-analysis,security: false-negative' 'M10 Static analysis' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I117  
**Milestone:** M10 Static analysis  
**Requirements:** FR-21  
**Labels:** difficulty: Medium, Priority: P2, feature, area: static-analysis

## Dependencies

None. You can start now.

## Summary

Flag persistent writes of vectors or maps that grow per call without a bound.

## What to do

1. Failing and passing samples.

## Acceptance criteria

- [ ] Reference crate clean

## Likely files

- `crates/lint/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I117 '[ZKS-I117] Lint: unbounded persistent storage growth' 'difficulty: Medium,Priority: P2,feature,area: static-analysis' 'M10 Static analysis' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I118  
**Milestone:** M10 Static analysis  
**Requirements:** FR-21  
**Labels:** difficulty: Medium, Priority: P2, feature, area: static-analysis

## Dependencies

None. You can start now.

## Summary

Flag persistent entries written without TTL handling.

## What to do

1. Failing and passing samples.

## Acceptance criteria

- [ ] Reference crate clean

## Likely files

- `crates/lint/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I118 '[ZKS-I118] Lint: persistent writes without extend_ttl' 'difficulty: Medium,Priority: P2,feature,area: static-analysis' 'M10 Static analysis' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I119  
**Milestone:** M10 Static analysis  
**Requirements:** FR-22  
**Labels:** difficulty: Medium, Priority: P2, feature, area: static-analysis, security: false-negative

## Dependencies

None. You can start now.

## Summary

A function that calls `require_auth` on a caller-supplied address without comparing it to the stored admin does not protect anything.

## What to do

1. Failing and passing samples including the reference pool's deposit.

## Acceptance criteria

- [ ] No new findings on the reference crate

## Likely files

- `crates/lint/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I119 '[ZKS-I119] Lint: require_auth on an argument instead of the stored admin' 'difficulty: Medium,Priority: P2,feature,area: static-analysis,security: false-negative' 'M10 Static analysis' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I120  
**Milestone:** M10 Static analysis  
**Requirements:** FR-22, NFR-02  
**Labels:** difficulty: Medium, Priority: P1, research, testing, area: static-analysis, security: false-positive, help-wanted

## Dependencies

None. You can start now.

## Summary

NFR-02 asks for few false positives on clean contracts. Run the lint on at least three licensed open-source Soroban contracts and classify each finding.

## What to do

1. Record repo, commit and license for every contract.
2. Classify each finding as true positive, false positive or unclear.

## Acceptance criteria

- [ ] Results table committed in docs
- [ ] False positives become issues

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Do not publish a live exploitable vulnerability; report privately first (SECURITY.md).
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I120 '[ZKS-I120] Run the lint on open-source Soroban contracts and record false positives' 'difficulty: Medium,Priority: P1,research,testing,area: static-analysis,security: false-positive,help-wanted' 'M10 Static analysis' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I121  
**Milestone:** M10 Static analysis  
**Requirements:** FR-22  
**Labels:** difficulty: Easy, Priority: P3, testing, area: static-analysis, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Assert exact locations so SARIF locations stay trustworthy.

## What to do

1. Add one test per rule.

## Acceptance criteria

- [ ] Every rule asserts line and column

## Likely files

- `crates/lint/tests/rules.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I121 '[ZKS-I121] Lint: exact line and column tests for every rule' 'difficulty: Easy,Priority: P3,testing,area: static-analysis,good first issue,help-wanted' 'M10 Static analysis' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I122  
**Milestone:** M10 Static analysis  
**Requirements:** FR-22  
**Labels:** difficulty: Easy, Priority: P2, documentation, area: static-analysis, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I024}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Write `docs/rules/` pages generated or copied from tested samples.

## What to do

1. Add a docs test that each example behaves as documented.

## Acceptance criteria

- [ ] One page per lint rule

## Likely files

- `docs/rules/`
- `crates/lint/tests/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I122 '[ZKS-I122] Document each lint rule with a failing and a passing example' 'difficulty: Easy,Priority: P2,documentation,area: static-analysis,good first issue,help-wanted' 'M10 Static analysis' ZKS-I024 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I123  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-15  
**Labels:** difficulty: Easy, Priority: P1, testing, reproducibility, area: groth16, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Any change to the fingerprint algorithm silently breaks existing deployments. Add fixed input/output vectors.

## What to do

1. Add at least three vectors including the toy key.

## Acceptance criteria

- [ ] Test fails when the algorithm changes

## Likely files

- `adapters/groth16-bn254/tests/adapter.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I123 '[ZKS-I123] Freeze the Groth16 key fingerprint with known-answer tests' 'difficulty: Easy,Priority: P1,testing,reproducibility,area: groth16,good first issue,help-wanted' 'M11 Keys and budgets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I124  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-15  
**Labels:** difficulty: Easy, Priority: P2, documentation, area: groth16, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Write the algorithm, domain tag and canonical form in `docs/FINGERPRINT.md`.

## What to do

1. Include the toy key vector.

## Acceptance criteria

- [ ] Linked from ARCHITECTURE.md

## Likely files

- `docs/FINGERPRINT.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I124 '[ZKS-I124] Document the canonical key representation and fingerprint' 'difficulty: Easy,Priority: P2,documentation,area: groth16,good first issue,help-wanted' 'M11 Keys and budgets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I125  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-15, FR-02  
**Labels:** difficulty: Easy, Priority: P2, enhancement, area: groth16, good first issue

## Dependencies

- **Blocked by {{ZKS-I042}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

If the config declares N public inputs and the key has a different number, report it.

## What to do

1. Add a finding or unsupported record with both numbers.

## Acceptance criteria

- [ ] Mismatch detected
- [ ] Match is silent

## Likely files

- `crates/checks/src/keys.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I125 '[ZKS-I125] Check the key'"'"'s input count against the configured public inputs' 'difficulty: Easy,Priority: P2,enhancement,area: groth16,good first issue' 'M11 Keys and budgets' ZKS-I042 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I126  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-15  
**Labels:** difficulty: Medium, Priority: P2, feature, area: groth16, security: soundness

## Dependencies

None. You can start now.

## Summary

Flag keys where alpha or beta is infinity, or gamma equals delta, as static warnings.

## What to do

1. Failing and passing tests with edited toy keys.

## Acceptance criteria

- [ ] Findings have location-free evidence and fix hints

## Likely files

- `adapters/groth16-bn254/src/proof.rs`
- `crates/checks/src/keys.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I126 '[ZKS-I126] Detect degenerate Groth16 keys' 'difficulty: Medium,Priority: P2,feature,area: groth16,security: soundness' 'M11 Keys and budgets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I127  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-22, FR-26  
**Labels:** difficulty: Medium, Priority: P2, research, area: groth16

## Dependencies

None. You can start now.

## Summary

arkworks cannot produce an infinity IC point. Find a reproducible circom or snarkjs path that does, with licenses.

## What to do

1. Document tool versions and commands.

## Acceptance criteria

- [ ] Ledger entry with a reproducible recipe

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I127 '[ZKS-I127] Research: obtain a circom key with an unused public input' 'difficulty: Medium,Priority: P2,research,area: groth16' 'M11 Keys and budgets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I128  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-22  
**Labels:** difficulty: Medium, Priority: P2, testing, area: groth16

## Dependencies

- **Blocked by {{ZKS-I127}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Store the key as data and test that the unconstrained input is detected.

## What to do

1. Add a provenance README next to the data.

## Acceptance criteria

- [ ] Detected by `check_verifying_key`

## Likely files

- `adapters/groth16-bn254/tests/data/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I128 '[ZKS-I128] Commit the circom key fixture with provenance' 'difficulty: Medium,Priority: P2,testing,area: groth16' 'M11 Keys and budgets' ZKS-I127 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I129  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-26, FR-22  
**Labels:** difficulty: Medium, Priority: P2, feature, area: corpus, security: false-negative

## Dependencies

- **Blocked by {{ZKS-I128}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add the case with a demonstration that a proof stays valid when the input changes.

## What to do

1. Exploit test without the kit.

## Acceptance criteria

- [ ] Detected on vulnerable, clean on fixed

## Likely files

- `corpus/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.
- This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I129 '[ZKS-I129] Corpus case: key with an unconstrained public input' 'difficulty: Medium,Priority: P2,feature,area: corpus,security: false-negative' 'M11 Keys and budgets' ZKS-I128 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I130  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-19  
**Labels:** difficulty: Medium, Priority: P2, feature, area: checks

## Dependencies

None. You can start now.

## Summary

Provide fixtures with maximum public inputs and maximum-magnitude scalars for budget runs.

## What to do

1. Use the toy prover shapes.

## Acceptance criteria

- [ ] Budget check accepts a list of named cases

## Likely files

- `crates/checks/src/budget.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I130 '[ZKS-I130] Generate worst-case budget fixtures' 'difficulty: Medium,Priority: P2,feature,area: checks' 'M11 Keys and budgets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I131  
**Milestone:** M11 Keys and budgets  
**Requirements:** FR-26, FR-20  
**Labels:** difficulty: Medium, Priority: P2, feature, area: corpus

## Dependencies

- **Blocked by {{ZKS-I130}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Add a verifier whose cost grows with unbounded inputs and an exploit exceeding a configured limit.

## What to do

1. Exploit and kit tests.

## Acceptance criteria

- [ ] ZKS-BUDGET-EXCEEDED detected on vulnerable, clean on fixed

## Likely files

- `corpus/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I131 '[ZKS-I131] Corpus case: cost grows with attacker input' 'difficulty: Medium,Priority: P2,feature,area: corpus' 'M11 Keys and budgets' ZKS-I130 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I132  
**Milestone:** M11 Keys and budgets  
**Requirements:** NFR-03  
**Labels:** difficulty: Medium, Priority: P3, benchmark, area: checks

## Dependencies

None. You can start now.

## Summary

Measure campaign runtime for the reference verifier with fixed seeds and record the method.

## What to do

1. Use `std::time::Instant` in a test or example; no new dependency.

## Acceptance criteria

- [ ] Numbers and machine recorded in docs/BENCHMARKS.md

## Likely files

- `docs/BENCHMARKS.md`

## Do not

- Do not claim numbers you did not measure.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Report only measured numbers with method, machine and versions. Do not extrapolate.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I132 '[ZKS-I132] Benchmark the mutation campaign runtime' 'difficulty: Medium,Priority: P3,benchmark,area: checks' 'M11 Keys and budgets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I133  
**Milestone:** M11 Keys and budgets  
**Requirements:** NFR-03  
**Labels:** difficulty: Medium, Priority: P3, performance, area: corpus

## Dependencies

None. You can start now.

## Summary

The summary takes about a minute in debug builds. Share expensive setup between runs without changing any result.

## What to do

1. Profile first and post the profile.
2. Keep every corpus test unchanged.

## Acceptance criteria

- [ ] Runtime reduced
- [ ] All 20 cases produce identical findings

## Likely files

- `corpus/src/runner.rs`

## Do not

- Do not skip or weaken any case to save time.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.
- Report only measured numbers with method, machine and versions. Do not extrapolate.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I133 '[ZKS-I133] Reduce the corpus summary runtime without changing results' 'difficulty: Medium,Priority: P3,performance,area: corpus' 'M11 Keys and budgets' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I134  
**Milestone:** M12 Corpus  
**Requirements:** FR-27  
**Labels:** difficulty: Medium, Priority: P2, research, area: corpus, security: threat-model, help-wanted

## Dependencies

None. You can start now.

## Summary

Survey public, already-fixed bugs (for example zksecurity/zkbugs, 0xPARC/zk-bug-tracker) and list those reproducible as contract-side cases.

## What to do

1. Record source, commit, license and fix status for each candidate.

## Acceptance criteria

- [ ] Candidate list with licenses
- [ ] No unfixed vulnerabilities included

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Never include an unfixed or privately reported bug.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I134 '[ZKS-I134] Research: public fixed ZK bugs that map to Soroban verifier or pool logic' 'difficulty: Medium,Priority: P2,research,area: corpus,security: threat-model,help-wanted' 'M12 Corpus' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I135  
**Milestone:** M12 Corpus  
**Requirements:** FR-27  
**Labels:** difficulty: Easy, Priority: P3, documentation, area: corpus, good first issue, help-wanted

## Dependencies

- **Blocked by {{ZKS-I134}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Write the steps and required metadata (source, commit, license, permission) for real cases.

## What to do

1. Extend `CONTRIBUTING.md` corpus section.

## Acceptance criteria

- [ ] Checklist includes license and disclosure checks

## Likely files

- `CONTRIBUTING.md`
- `docs/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I135 '[ZKS-I135] Corpus: template and checklist for adding a real fixed-bug case' 'difficulty: Easy,Priority: P3,documentation,area: corpus,good first issue,help-wanted' 'M12 Corpus' ZKS-I134 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I136  
**Milestone:** M12 Corpus  
**Requirements:** FR-27  
**Labels:** difficulty: Easy, Priority: P2, documentation, area: corpus, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Render `corpus/cases.json` into `docs/corpus/<id>.md` and test that they are in sync.

## What to do

1. Add a small renderer script and a sync test.

## Acceptance criteria

- [ ] 20 pages generated
- [ ] Test fails when stale

## Likely files

- `docs/corpus/`
- `scripts/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I136 '[ZKS-I136] Generate a documentation page per corpus case' 'difficulty: Easy,Priority: P2,documentation,area: corpus,good first issue,help-wanted' 'M12 Corpus' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I137  
**Milestone:** M12 Corpus  
**Requirements:** FR-26  
**Labels:** difficulty: Easy, Priority: P3, testing, area: corpus, good first issue

## Dependencies

None. You can start now.

## Summary

Today `resource_exhaustion` and `false_privacy_claim` have no case. Make the summary print uncovered classes.

## What to do

1. Add to the summary Markdown and test it.

## Acceptance criteria

- [ ] Uncovered classes listed

## Likely files

- `corpus/src/summary.rs`
- `corpus/tests/summary.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I137 '[ZKS-I137] Report taxonomy classes without a corpus case' 'difficulty: Easy,Priority: P3,testing,area: corpus,good first issue' 'M12 Corpus' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I138  
**Milestone:** M13 Documentation  
**Requirements:** FR-32  
**Labels:** difficulty: Medium, Priority: P1, documentation, area: cli

## Dependencies

None. You can start now.

## Summary

Walk through install, init, checking the sample repository, reading the report and running the corpus.

## What to do

1. Run every command on a clean checkout and paste real output.

## Acceptance criteria

- [ ] Commands verified (say on which OS)
- [ ] Linked from README

## Likely files

- `docs/tutorials/groth16.md`

## Do not

- No unverified commands.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I138 '[ZKS-I138] Tutorial: Groth16 from install to first report' 'difficulty: Medium,Priority: P1,documentation,area: cli' 'M13 Documentation' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I139  
**Milestone:** M13 Documentation  
**Requirements:** FR-32  
**Labels:** difficulty: Medium, Priority: P2, documentation, area: pool

## Dependencies

- **Blocked by {{ZKS-I036}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Show how to implement a `PoolTarget` and `ProofFactory`, or use the config-based path.

## What to do

1. Use the corpus pool as the worked example; the example must compile.

## Acceptance criteria

- [ ] Example compiles in CI

## Likely files

- `docs/tutorials/pool.md`
- `crates/checks/examples/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I139 '[ZKS-I139] Tutorial: write a pool harness for your own contract' 'difficulty: Medium,Priority: P2,documentation,area: pool' 'M13 Documentation' ZKS-I036 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I140  
**Milestone:** M13 Documentation  
**Requirements:** FR-32  
**Labels:** difficulty: Easy, Priority: P3, documentation, area: corpus, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Step-by-step walkthrough of the exploit test, kit test and metadata entry.

## What to do

1. Use an existing case as the example.

## Acceptance criteria

- [ ] Steps match the repository

## Likely files

- `docs/tutorials/corpus-case.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I140 '[ZKS-I140] Tutorial: add a corpus case' 'difficulty: Easy,Priority: P3,documentation,area: corpus,good first issue,help-wanted' 'M13 Documentation' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I141  
**Milestone:** M13 Documentation  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P2, documentation, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

For each of the 32 requirements, link the code and the tests that cover it.

## What to do

1. Generate by hand; add a docs test that every path in the table exists.

## Acceptance criteria

- [ ] 32 rows
- [ ] Links valid

## Likely files

- `docs/TRACEABILITY.md`
- `crates/core/tests/docs.rs`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I141 '[ZKS-I141] Requirement traceability table (FR to code to tests)' 'difficulty: Easy,Priority: P2,documentation,good first issue,help-wanted' 'M13 Documentation' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I142  
**Milestone:** M13 Documentation  
**Requirements:** NFR-11  
**Labels:** difficulty: Medium, Priority: P2, documentation, security: threat-model

## Dependencies

None. You can start now.

## Summary

Describe attackers, assets, trust boundaries and what is out of scope, using the twelve-class taxonomy.

## What to do

1. Cite PROJECT_CONTEXT.md; add nothing the tool does not address.

## Acceptance criteria

- [ ] Each class links to rules and checklist items

## Likely files

- `docs/THREAT_MODEL.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I142 '[ZKS-I142] Write docs/THREAT_MODEL.md from the project context' 'difficulty: Medium,Priority: P2,documentation,security: threat-model' 'M13 Documentation' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I143  
**Milestone:** M13 Documentation  
**Requirements:** NFR-13  
**Labels:** difficulty: Easy, Priority: P2, documentation, security: threat-model, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Gather every limitation now spread over STATUS, HARNESS and the checks.

## What to do

1. Link each item to the issue that would address it.

## Acceptance criteria

- [ ] Page linked from README

## Likely files

- `docs/LIMITATIONS.md`
- `README.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I143 '[ZKS-I143] Consolidate '"'"'what this tool cannot see'"'"' in one page' 'difficulty: Easy,Priority: P2,documentation,security: threat-model,good first issue,help-wanted' 'M13 Documentation' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I144  
**Milestone:** M13 Documentation  
**Requirements:** NFR-11  
**Labels:** difficulty: Easy, Priority: P3, documentation, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Answer the questions new users will have.

## What to do

1. Keep answers short and link to detail.

## Acceptance criteria

- [ ] At least ten questions

## Likely files

- `docs/FAQ.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I144 '[ZKS-I144] FAQ: why checks are skipped or unsupported, and what native means' 'difficulty: Easy,Priority: P3,documentation,good first issue,help-wanted' 'M13 Documentation' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I145  
**Milestone:** M13 Documentation  
**Requirements:** FR-30  
**Labels:** difficulty: Easy, Priority: P2, documentation, area: ci

## Dependencies

- **Blocked by {{ZKS-I027}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Write a verified workflow snippet that uploads the report.

## What to do

1. Test the snippet in a scratch repository.

## Acceptance criteria

- [ ] Snippet verified

## Likely files

- `docs/CI.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I145 '[ZKS-I145] Documentation: using SARIF output in GitHub Actions' 'difficulty: Easy,Priority: P2,documentation,area: ci' 'M13 Documentation' ZKS-I027 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I146  
**Milestone:** M14 Release readiness  
**Requirements:** FR-30  
**Labels:** difficulty: Medium, Priority: P2, feature, area: ci, area: cli

## Dependencies

- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I027}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Wrap `zk-sentinel check` as a composite action with pinned versions and SARIF upload.

## What to do

1. Least-privilege permissions; no secrets.

## Acceptance criteria

- [ ] Example workflow uses the action

## Likely files

- `action.yml`
- `docs/CI.md`

## Do not

- Pin every third-party action by commit SHA.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I146 '[ZKS-I146] Provide a GitHub Action wrapper' 'difficulty: Medium,Priority: P2,feature,area: ci,area: cli' 'M14 Release readiness' ZKS-I013,ZKS-I027 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I147  
**Milestone:** M14 Release readiness  
**Requirements:** NFR-06  
**Labels:** difficulty: Easy, Priority: P1, research, area: soroban, security: threat-model, good first issue, help-wanted

## Dependencies

None. You can start now.

## Summary

Verify the live protocol and whether CAP-74, CAP-75 and CAP-80 semantics changed after Protocol 26. The Protocol 28 outcome was never verified.

## What to do

1. Cite official sources with dates.

## Acceptance criteria

- [ ] Ledger entry with sources

## Likely files

- `docs/RESEARCH_LEDGER.md`

## Do not

- Research only.
- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.
- Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.
- Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I147 '[ZKS-I147] Research: current mainnet protocol and ZK host-function status' 'difficulty: Easy,Priority: P1,research,area: soroban,security: threat-model,good first issue,help-wanted' 'M14 Release readiness' '' "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I148  
**Milestone:** M14 Release readiness  
**Requirements:** NFR-06  
**Labels:** difficulty: Easy, Priority: P2, documentation, area: reporting

## Dependencies

- **Blocked by {{ZKS-I147}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

Update the host-function assumption text printed in reports and in docs.

## What to do

1. Keep wording factual and dated.

## Acceptance criteria

- [ ] Text matches the ledger

## Likely files

- `crates/cli/src/lib.rs`
- `docs/`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I148 '[ZKS-I148] Update report assumptions after the protocol check' 'difficulty: Easy,Priority: P2,documentation,area: reporting' 'M14 Release readiness' ZKS-I147 "$BODY"

read -r -d '' BODY <<'ZKS_EOF' || true
**Backlog ID:** ZKS-I149  
**Milestone:** M14 Release readiness  
**Requirements:** NFR-10  
**Labels:** difficulty: Easy, Priority: P2, documentation

## Dependencies

- **Blocked by {{ZKS-I002}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I013}}.** Wait until it is merged into `main` before you start.
- **Blocked by {{ZKS-I005}}.** Wait until it is merged into `main` before you start.

If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.

## Summary

List what must be true before tagging v0.1.0: license, CI green, audit clean, Wasm budgets, SARIF verified, two backends, tutorial timed.

## What to do

1. Link each item to its issue.

## Acceptance criteria

- [ ] Checklist references real issues

## Likely files

- `docs/RELEASING.md`

## Do not

- Change files outside the list above without agreeing it in this issue first.
- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.
- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.

## Safety measures

- Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.
- No network access in tests or tools by default. Fixtures are data, never executable code.
- Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.
- Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.
- No secrets, keys or private audit material in code, tests, logs or the PR text.
- Do not weaken, delete or loosen an existing test to make your change pass.

## Before you open the pull request

1. Comment on this issue to claim it and wait for the maintainer to assign it.
2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.
3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.
4. Write `Closes #<this issue>` in the pull request.
ZKS_EOF
create ZKS-I149 '[ZKS-I149] Write docs/RELEASING.md' 'difficulty: Easy,Priority: P2,documentation' 'M14 Release readiness' ZKS-I002,ZKS-I013,ZKS-I005 "$BODY"
