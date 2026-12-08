# Prompt: open the project's issues with an agent

Copy everything inside the box into an AI agent that has a terminal and a logged-in GitHub CLI (`gh`) with permission to create issues, labels and milestones on the repository.

```text
You are helping the maintainer of Soroban ZK Sentinel open GitHub issues for the remaining work. Do not change any code or any file in the repository.

Repository: <OWNER>/<REPO>   (replace before running)

1. Read docs/ISSUES_BACKLOG.md and docs/issues/backlog.json. They define 149 small issues (ZKS-I001 .. ZKS-I149) with titles, labels, milestone, requirement IDs, blockers, steps and acceptance criteria. Read CONTRIBUTING.md for context.
2. Run `gh auth status`. If you are not logged in or lack permission, stop and tell the maintainer; never print or store a token.
3. Dry run first:
     REPO=<OWNER>/<REPO> ./scripts/create_labels.sh
     REPO=<OWNER>/<REPO> ./scripts/create_issues.sh
   Show the maintainer the 42 label lines and the 149 issue lines. Wait for a go-ahead.
4. After the go-ahead:
     REPO=<OWNER>/<REPO> DRY_RUN=0 ./scripts/create_labels.sh
     REPO=<OWNER>/<REPO> DRY_RUN=0 ./scripts/create_issues.sh
   The issue script creates milestones if missing, creates issues strictly in dependency order, skips an issue whose title already exists, and rewrites each "Blocked by ZKS-Ixxx" into a real issue reference (#N).
5. If the script fails midway, change nothing in the repository; report the failing issue and rerun (it skips existing ones).
6. Verify: `gh issue list --repo <OWNER>/<REPO> --state all --limit 500 --json number,title,labels,milestone`. Confirm that all 149 issues exist exactly once, each with a milestone and its labels, and that no issue body still contains the text "{{ZKS-".
7. Do not assign anyone, pin, close or comment on any issue, and do not create branches or pull requests. The six `Priority: P0` issues and the two maintainer-only issues (ZKS-I001, ZKS-I005) are for the repository owner.
8. Report back with a table: backlog ID, GitHub issue number and URL, milestone, labels, blocked-by numbers. Mention anything skipped or failed.

Rules: never paste secrets anywhere; do not invent issues beyond the backlog; if you think an issue is wrong or too large, say so in your report instead of changing it; keep the issue text exactly as generated.
```

If you prefer to do it yourself, the same commands work without an agent:

```bash
gh auth login                                              # once
REPO=owner/name ./scripts/create_labels.sh                 # dry run
REPO=owner/name ./scripts/create_issues.sh                 # dry run
REPO=owner/name DRY_RUN=0 ./scripts/create_labels.sh
REPO=owner/name DRY_RUN=0 ./scripts/create_issues.sh
```
