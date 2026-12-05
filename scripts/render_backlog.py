#!/usr/bin/env python3
import json
import pathlib
import shlex

root = pathlib.Path(__file__).resolve().parent.parent
issues = json.loads((root / "docs/issues/backlog.json").read_text())["issues"]

markdown = [
    "# Issue backlog",
    "",
    "Small, independently reviewable tasks for the remaining work. This file is generated from `docs/issues/backlog.json`; edit the JSON and regenerate (`python3 scripts/render_backlog.py`). Use `scripts/create_issues.sh` (or `docs/AGENT_ISSUE_PROMPT.md`) to open them on GitHub.",
    "",
    "Requirement IDs refer to `docs/PROJECT_CONTEXT.md`.",
    "",
]
milestones = []
for issue in issues:
    if issue["milestone"] not in milestones:
        milestones.append(issue["milestone"])
for milestone in milestones:
    markdown.append(f"## {milestone}\n")
    for issue in issues:
        if issue["milestone"] != milestone:
            continue
        markdown.append(f"### {issue['id']}: {issue['title']}\n")
        markdown.append(f"- Labels: {', '.join(issue['labels'])}")
        markdown.append(f"- Requirements: {', '.join(issue['requirements'])}")
        markdown.append(f"- Difficulty: {issue['difficulty']}")
        if issue["depends_on"]:
            markdown.append(f"- Depends on: {issue['depends_on']}")
        if issue["files"]:
            markdown.append("- Likely files: " + ", ".join(f"`{f}`" for f in issue["files"]))
        markdown.append(f"\n{issue['summary']}\n")
        markdown.append("Acceptance criteria:\n")
        for item in issue["acceptance"]:
            markdown.append(f"- [ ] {item}")
        markdown.append("")
(root / "docs/ISSUES_BACKLOG.md").write_text("\n".join(markdown))


def body(issue):
    parts = [
        f"**Backlog ID:** {issue['id']}  ",
        f"**Milestone:** {issue['milestone']}  ",
        f"**Requirements:** {', '.join(issue['requirements'])}  ",
        f"**Difficulty:** {issue['difficulty']}",
    ]
    if issue["depends_on"]:
        parts.append(f"**Depends on:** {issue['depends_on']} (open it first)")
    parts += ["", issue["summary"], "", "## Acceptance criteria", ""]
    parts += [f"- [ ] {item}" for item in issue["acceptance"]]
    if issue["files"]:
        parts += ["", "## Likely files", ""] + [f"- `{f}`" for f in issue["files"]]
    parts += [
        "",
        "## Before you start",
        "",
        "Read `CONTRIBUTING.md`. Keep the change to one small patch with its tests, and say what you ran.",
    ]
    return "\n".join(parts)


script = [
    "#!/usr/bin/env bash",
    "# Creates one GitHub issue per backlog entry using the GitHub CLI.",
    "# Usage: REPO=owner/name ./scripts/create_issues.sh        (dry run by default)",
    "#        REPO=owner/name DRY_RUN=0 ./scripts/create_issues.sh",
    "set -euo pipefail",
    ': "${REPO:?set REPO=owner/name}"',
    'DRY_RUN="${DRY_RUN:-1}"',
    'if [ "$DRY_RUN" = "0" ]; then gh auth status >/dev/null; fi',
    "",
    "ensure_milestone() {",
    '  if [ "$DRY_RUN" = "0" ]; then gh api -X POST "repos/$REPO/milestones" -f title="$1" >/dev/null 2>&1 || true; fi',
    "}",
    "",
    "ensure_label() {",
    '  if [ "$DRY_RUN" = "0" ]; then gh label create "$1" --repo "$REPO" --force >/dev/null 2>&1 || true; fi',
    "}",
    "",
    "create() {",
    '  local title="$1" labels="$2" milestone="$3" body="$4"',
    '  if [ "$DRY_RUN" = "1" ]; then',
    '    printf "DRY RUN: %s [labels: %s] [milestone: %s]\\n" "$title" "$labels" "$milestone"',
    "    return",
    "  fi",
    '  IFS="," read -ra L <<< "$labels"',
    '  local args=()',
    '  for l in "${L[@]}"; do ensure_label "$l"; args+=(--label "$l"); done',
    '  ensure_milestone "$milestone"',
    '  if existing=$(gh issue list --repo "$REPO" --state all --search "in:title \\"$title\\"" --json title --jq ".[].title" | grep -Fx -- "$title"); then',
    '    echo "exists, skipping: $title"; return',
    "  fi",
    '  gh issue create --repo "$REPO" --title "$title" --body "$body" --milestone "$milestone" "${args[@]}"',
    "}",
    "",
]
for issue in issues:
    title = f"[{issue['id']}] {issue['title']}"
    label_list = list(issue["labels"])
    if issue["difficulty"] == "good first issue" and "good first issue" not in label_list:
        label_list.append("good first issue")
    labels = ",".join(label_list)
    text = body(issue)
    assert "ZKS_EOF" not in text
    script.append("read -r -d '' BODY <<'ZKS_EOF' || true")
    script.append(text)
    script.append("ZKS_EOF")
    script.append(f"create {shlex.quote(title)} {shlex.quote(labels)} {shlex.quote(issue['milestone'])} \"$BODY\"")
    script.append("")
(root / "scripts/create_issues.sh").write_text("\n".join(script))
