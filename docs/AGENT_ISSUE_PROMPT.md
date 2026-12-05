# Prompt: open the project's issues with an agent

Copy everything inside the box into an AI agent that has a terminal and a logged-in GitHub CLI (`gh`) with permission to create issues, labels and milestones on the repository.

```text
You are helping the maintainer of Soroban ZK Sentinel open GitHub issues for the remaining work. Do not change any code.

Repository: <OWNER>/<REPO>   (replace before running)

1. Read docs/ISSUES_BACKLOG.md and docs/issues/backlog.json in the repository. They define 36 small issues (ZKS-I01 .. ZKS-I36) with titles, labels, milestone, requirement IDs, difficulty, dependencies, acceptance criteria and likely files. Read CONTRIBUTING.md and docs/ROADMAP.md for context.
2. Run `gh auth status`. If you are not logged in or lack permission, stop and tell the maintainer; never print or store a token.
3. Do a dry run first: `REPO=<OWNER>/<REPO> ./scripts/create_issues.sh` and show the maintainer the list of 36 titles. Wait for a go-ahead.
4. After the go-ahead run `REPO=<OWNER>/<REPO> DRY_RUN=0 ./scripts/create_issues.sh`. It creates the labels and milestones if missing, skips issues whose title already exists, and creates one issue per backlog entry.
5. If the script fails midway, fix nothing in the repository; report the failing issue and rerun (it skips existing ones).
6. Verify: list the created issues with `gh issue list --repo <OWNER>/<REPO> --limit 100 --json number,title,labels,milestone` and confirm all 36 exist exactly once, each with a milestone and labels.
7. The script already adds the label `good first issue` to every issue whose difficulty is "good first issue". Confirm that in the listing. Do not assign anyone.
8. Pin nothing, close nothing, comment on nothing, and do not create pull requests or branches.
9. Report back with a table: backlog ID, GitHub issue number and URL, milestone, labels. Mention anything skipped or failed.

Rules: do not paste secrets anywhere; do not invent issues beyond the backlog; if you think an issue is wrong or too large, say so in your report instead of changing it; keep issue text exactly as generated.
```

If you prefer to do it yourself, the same two commands work without an agent:

```bash
REPO=owner/name ./scripts/create_issues.sh              # dry run
REPO=owner/name DRY_RUN=0 ./scripts/create_issues.sh    # create
```
