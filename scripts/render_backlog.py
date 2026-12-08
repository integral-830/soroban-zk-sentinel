#!/usr/bin/env python3
import json
import pathlib
import shlex

root = pathlib.Path(__file__).resolve().parent.parent
data = json.loads((root / "docs/issues/backlog.json").read_text())
issues = data["issues"]

LABEL_COLORS = {
    "difficulty: Easy": "0e8a16",
    "difficulty: Medium": "fbca04",
    "difficulty: Hard": "d93f0b",
    "difficulty: Expert": "5319e7",
    "Priority: P0": "b60205",
    "Priority: P1": "d93f0b",
    "Priority: P2": "fbca04",
    "Priority: P3": "c5def5",
    "good first issue": "7057ff",
    "help-wanted": "008672",
    "bug": "d73a4a",
    "enhancement": "a2eeef",
    "feature": "0075ca",
    "documentation": "0075ca",
    "refactor": "cfd3d7",
    "performance": "fef2c0",
    "research": "d4c5f9",
    "testing": "bfdadc",
    "regression": "e99695",
    "benchmark": "c2e0c6",
    "reproducibility": "bfd4f2",
    "coverage": "c5def5",
}


def color(label):
    if label in LABEL_COLORS:
        return LABEL_COLORS[label]
    if label.startswith("security:"):
        return "b60205"
    if label.startswith("area:"):
        return "1d76db"
    return "ededed"


def describe(label):
    if label.startswith("difficulty:"):
        return "Estimated difficulty of the task"
    if label.startswith("Priority:"):
        return "Maintainer priority (P0 highest)"
    if label.startswith("security:"):
        return "Security relevance or detector-quality class"
    if label.startswith("area:"):
        return "Part of the project this touches"
    return label


COMMON_SAFETY = [
    "Hostile or malformed input must give a controlled error. Never `unwrap` or `expect` on attacker-controlled data, and bound sizes, counts and run time.",
    "No network access in tests or tools by default. Fixtures are data, never executable code.",
    "Never describe a clean run as secure, safe, audited or bug-free. Anything unsupported or skipped must be recorded with a reason, never hidden.",
    "Add no dependency unless this issue requires it; if you must, justify it, pin it and check its license.",
    "No secrets, keys or private audit material in code, tests, logs or the PR text.",
    "Do not weaken, delete or loosen an existing test to make your change pass.",
]


def extra_safety(issue):
    labels = set(issue["labels"])
    extra = []
    if "research" in labels:
        extra.append("Research only. Cite the source URL, version or commit, access date and confidence for every fact. If the evidence is insufficient, say what is unknown; never invent APIs or protocol behaviour.")
    if "area: corpus" in labels:
        extra.append("Prefer synthetic cases or already-fixed public bugs with source, commit and license recorded. Never publish an unfixed vulnerability (see SECURITY.md). The corpus is self-authored and is not a measure of real-world recall.")
    if "area: ci" in labels:
        extra.append("Use least-privilege `permissions`, never `pull_request_target` with untrusted code, pin third-party actions by commit SHA, and keep secrets out of logs.")
    if "area: cryptography" in labels:
        extra.append("No custom cryptography. Use audited libraries and document byte order, subgroup, canonical-encoding and error-behaviour assumptions with sources.")
    if any(l in labels for l in ("security: false-positive", "security: false-negative", "security: soundness")):
        extra.append("This change can make reports misleading. Add tests in both directions (flaw detected, clean code not flagged) and keep the reference crate and contracts free of findings.")
    if "area: fuzzing" in labels:
        extra.append("Fuzzing and mutation runs must be seeded, deterministic for a given seed, and bounded in input size, iterations and time. Record the seed in failure output.")
    if "area: static-analysis" in labels:
        extra.append("Every rule needs a failing sample and a passing sample, and must produce zero findings on `reference/`.")
    if "area: soroban" in labels:
        extra.append("Record the exact tool and SDK versions you used. Native test runs and Wasm runs can differ; say which one you measured.")
    if "benchmark" in labels or "performance" in labels:
        extra.append("Report only measured numbers with method, machine and versions. Do not extrapolate.")
    if issue.get("owner"):
        extra.append("Maintainer task: only repository owners can complete this. Contributors should not start it.")
    return extra


def issue_body(issue):
    lines = []
    lines.append(f"**Backlog ID:** {issue['id']}  ")
    lines.append(f"**Milestone:** {issue['milestone']}  ")
    lines.append(f"**Requirements:** {', '.join(issue['requirements'])}  ")
    lines.append(f"**Labels:** {', '.join(issue['labels'])}")
    lines.append("")
    lines.append("## Dependencies")
    lines.append("")
    if issue["depends_on"]:
        for dep in issue["depends_on"]:
            lines.append(f"- **Blocked by {{{{{dep}}}}}.** Wait until it is merged into `main` before you start.")
        lines.append("")
        lines.append("If a blocker is still open, comment here and pick a different issue. Do not build on someone else's unmerged branch.")
    else:
        lines.append("None. You can start now.")
    lines.append("")
    lines.append("## Summary")
    lines.append("")
    lines.append(issue["summary"])
    lines.append("")
    lines.append("## What to do")
    lines.append("")
    for n, step in enumerate(issue["steps"], 1):
        lines.append(f"{n}. {step}")
    lines.append("")
    lines.append("## Acceptance criteria")
    lines.append("")
    for item in issue["acceptance"]:
        lines.append(f"- [ ] {item}")
    lines.append("")
    if issue["files"]:
        lines.append("## Likely files")
        lines.append("")
        for f in issue["files"]:
            lines.append(f"- `{f}`")
        lines.append("")
    lines.append("## Do not")
    lines.append("")
    if issue["avoid"]:
        lines.append(f"- {issue['avoid']}")
    lines.append("- Change files outside the list above without agreeing it in this issue first.")
    lines.append("- Change public behaviour, rule IDs, report or configuration formats, or the meaning of existing tests unless this issue says so.")
    lines.append("- Let the change grow. Keep it to one small patch; if it is getting larger, stop and ask to split the issue.")
    lines.append("")
    lines.append("## Safety measures")
    lines.append("")
    for item in COMMON_SAFETY + extra_safety(issue):
        lines.append(f"- {item}")
    lines.append("")
    lines.append("## Before you open the pull request")
    lines.append("")
    lines.append("1. Comment on this issue to claim it and wait for the maintainer to assign it.")
    lines.append("2. Read `CONTRIBUTING.md` and fill in every section of the pull request template.")
    lines.append("3. Run and paste the real output of `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`.")
    lines.append("4. Write `Closes #<this issue>` in the pull request.")
    return "\n".join(lines)


milestones = []
for issue in issues:
    if issue["milestone"] not in milestones:
        milestones.append(issue["milestone"])

md = [
    "# Issue backlog",
    "",
    f"{len(issues)} small, independently reviewable tasks for the remaining work, in {len(milestones)} milestones. This file is generated from `docs/issues/backlog.json`; edit the JSON and run `python3 scripts/render_backlog.py`. Create the issues on GitHub with `scripts/create_issues.sh` (or `docs/AGENT_ISSUE_PROMPT.md`).",
    "",
    "Requirement IDs refer to `docs/PROJECT_CONTEXT.md`. **Every issue lists the issues that block it. Do not start an issue until all its blockers are merged into `main`.**",
    "",
    "## Index",
    "",
    "| ID | Title | Milestone | Blocked by |",
    "|---|---|---|---|",
]
for issue in issues:
    md.append(f"| {issue['id']} | {issue['title']} | {issue['milestone']} | {', '.join(issue['depends_on']) or '-'} |")
md.append("")
for milestone in milestones:
    md.append(f"## {milestone}\n")
    for issue in issues:
        if issue["milestone"] != milestone:
            continue
        md.append(f"### {issue['id']}: {issue['title']}\n")
        md.append(f"- Labels: {', '.join(issue['labels'])}")
        md.append(f"- Requirements: {', '.join(issue['requirements'])}")
        md.append(f"- Blocked by: {', '.join(issue['depends_on']) or 'none'}")
        if issue["files"]:
            md.append("- Likely files: " + ", ".join(f"`{f}`" for f in issue["files"]))
        md.append(f"\n{issue['summary']}\n")
        md.append("What to do:\n")
        for n, step in enumerate(issue["steps"], 1):
            md.append(f"{n}. {step}")
        md.append("\nAcceptance criteria:\n")
        for item in issue["acceptance"]:
            md.append(f"- [ ] {item}")
        md.append("")
(root / "docs/ISSUES_BACKLOG.md").write_text("\n".join(md))

TAXONOMY = (
    ["good first issue", "help-wanted"]
    + [f"difficulty: {x}" for x in ("Expert", "Hard", "Medium", "Easy")]
    + [f"security: {x}" for x in ("Critical", "High", "medium", "low", "false-positive", "false-negative", "soundness", "threat-model")]
    + [f"Priority: {x}" for x in ("P0", "P1", "P2", "P3")]
    + ["bug", "enhancement", "feature", "documentation", "refactor", "performance", "research", "testing", "regression", "benchmark", "reproducibility", "coverage"]
    + [f"area: {x}" for x in ("cryptography", "groth16", "soroban", "verifier", "pool", "corpus", "checks", "static-analysis", "fuzzing", "cli", "reporting", "ci")]
)
all_labels = list(TAXONOMY)
for issue in issues:
    for label in issue["labels"]:
        assert label in TAXONOMY, f"{issue['id']}: label {label} is not in the taxonomy"

labels_script = [
    "#!/usr/bin/env bash",
    "# Creates the project's labels with the GitHub CLI (safe to re-run).",
    "# Usage: REPO=owner/name ./scripts/create_labels.sh      (dry run by default)",
    "#        REPO=owner/name DRY_RUN=0 ./scripts/create_labels.sh",
    "set -euo pipefail",
    ': "${REPO:?set REPO=owner/name}"',
    'DRY_RUN="${DRY_RUN:-1}"',
    "label() {",
    '  if [ "$DRY_RUN" = "1" ]; then printf "DRY RUN: label %s (#%s)\\n" "$1" "$2"; return; fi',
    '  gh label create "$1" --repo "$REPO" --color "$2" --description "$3" --force >/dev/null',
    "}",
    "",
]
for label in all_labels:
    labels_script.append(f"label {shlex.quote(label)} {color(label)} {shlex.quote(describe(label))}")
(root / "scripts/create_labels.sh").write_text("\n".join(labels_script) + "\n")

script = [
    "#!/usr/bin/env bash",
    "# Creates one GitHub issue per backlog entry using the GitHub CLI.",
    "# Blockers are written as real issue numbers (#N) because issues are created in dependency order.",
    "# Usage: REPO=owner/name ./scripts/create_issues.sh        (dry run by default)",
    "#        REPO=owner/name DRY_RUN=0 ./scripts/create_issues.sh",
    "set -euo pipefail",
    ': "${REPO:?set REPO=owner/name}"',
    'DRY_RUN="${DRY_RUN:-1}"',
    "declare -A NUM",
    'HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"',
    'if [ "$DRY_RUN" = "0" ]; then gh auth status >/dev/null; "$HERE/create_labels.sh"; fi',
    "",
    "ensure_milestone() {",
    '  if [ "$DRY_RUN" = "0" ]; then gh api -X POST "repos/$REPO/milestones" -f title="$1" >/dev/null 2>&1 || true; fi',
    "}",
    "",
    "create() {",
    '  local id="$1" title="$2" labels="$3" milestone="$4" deps="$5" body="$6"',
    '  if [ "$DRY_RUN" = "1" ]; then',
    '    printf "DRY RUN: %s [labels: %s] [milestone: %s] [blocked by: %s]\\n" "$title" "$labels" "$milestone" "${deps:-none}"',
    "    return",
    "  fi",
    '  local existing',
    '  existing=$(gh issue list --repo "$REPO" --state all --limit 500 --json number,title --jq ".[] | select(.title == \\"$title\\") | .number" | head -n1)',
    '  if [ -n "$existing" ]; then',
    '    NUM[$id]="$existing"; echo "exists (#$existing), skipping: $title"; return',
    "  fi",
    '  if [ -n "$deps" ]; then',
    '    IFS="," read -ra D <<< "$deps"',
    '    for d in "${D[@]}"; do',
    '      if [ -z "${NUM[$d]:-}" ]; then echo "error: blocker $d of $id has no issue number yet" >&2; exit 1; fi',
    '      body="${body//\\{\\{$d\\}\\}/#${NUM[$d]}}"',
    "    done",
    "  fi",
    '  ensure_milestone "$milestone"',
    '  local url',
    '  url=$(gh issue create --repo "$REPO" --title "$title" --body "$body" --milestone "$milestone" --label "$labels")',
    '  NUM[$id]="${url##*/}"',
    '  echo "created #${NUM[$id]}: $title"',
    "}",
    "",
]
for issue in issues:
    assert '"' not in issue["title"], issue["id"]
    title = f"[{issue['id']}] {issue['title']}"
    text = issue_body(issue)
    assert "ZKS_EOF" not in text
    script.append("read -r -d '' BODY <<'ZKS_EOF' || true")
    script.append(text)
    script.append("ZKS_EOF")
    script.append(
        "create {id} {title} {labels} {ms} {deps} \"$BODY\"".format(
            id=shlex.quote(issue["id"]),
            title=shlex.quote(title),
            labels=shlex.quote(",".join(issue["labels"])),
            ms=shlex.quote(issue["milestone"]),
            deps=shlex.quote(",".join(issue["depends_on"])),
        )
    )
    script.append("")
(root / "scripts/create_issues.sh").write_text("\n".join(script))
