#!/usr/bin/env bash
# Creates the project's labels with the GitHub CLI (safe to re-run).
# Usage: REPO=owner/name ./scripts/create_labels.sh      (dry run by default)
#        REPO=owner/name DRY_RUN=0 ./scripts/create_labels.sh
set -euo pipefail
: "${REPO:?set REPO=owner/name}"
DRY_RUN="${DRY_RUN:-1}"
label() {
  if [ "$DRY_RUN" = "1" ]; then printf "DRY RUN: label %s (#%s)\n" "$1" "$2"; return; fi
  gh label create "$1" --repo "$REPO" --color "$2" --description "$3" --force >/dev/null
}

label 'good first issue' 7057ff 'good first issue'
label help-wanted 008672 help-wanted
label 'difficulty: Expert' 5319e7 'Estimated difficulty of the task'
label 'difficulty: Hard' d93f0b 'Estimated difficulty of the task'
label 'difficulty: Medium' fbca04 'Estimated difficulty of the task'
label 'difficulty: Easy' 0e8a16 'Estimated difficulty of the task'
label 'security: Critical' b60205 'Security relevance or detector-quality class'
label 'security: High' b60205 'Security relevance or detector-quality class'
label 'security: medium' b60205 'Security relevance or detector-quality class'
label 'security: low' b60205 'Security relevance or detector-quality class'
label 'security: false-positive' b60205 'Security relevance or detector-quality class'
label 'security: false-negative' b60205 'Security relevance or detector-quality class'
label 'security: soundness' b60205 'Security relevance or detector-quality class'
label 'security: threat-model' b60205 'Security relevance or detector-quality class'
label 'Priority: P0' b60205 'Maintainer priority (P0 highest)'
label 'Priority: P1' d93f0b 'Maintainer priority (P0 highest)'
label 'Priority: P2' fbca04 'Maintainer priority (P0 highest)'
label 'Priority: P3' c5def5 'Maintainer priority (P0 highest)'
label bug d73a4a bug
label enhancement a2eeef enhancement
label feature 0075ca feature
label documentation 0075ca documentation
label refactor cfd3d7 refactor
label performance fef2c0 performance
label research d4c5f9 research
label testing bfdadc testing
label regression e99695 regression
label benchmark c2e0c6 benchmark
label reproducibility bfd4f2 reproducibility
label coverage c5def5 coverage
label 'area: cryptography' 1d76db 'Part of the project this touches'
label 'area: groth16' 1d76db 'Part of the project this touches'
label 'area: soroban' 1d76db 'Part of the project this touches'
label 'area: verifier' 1d76db 'Part of the project this touches'
label 'area: pool' 1d76db 'Part of the project this touches'
label 'area: corpus' 1d76db 'Part of the project this touches'
label 'area: checks' 1d76db 'Part of the project this touches'
label 'area: static-analysis' 1d76db 'Part of the project this touches'
label 'area: fuzzing' 1d76db 'Part of the project this touches'
label 'area: cli' 1d76db 'Part of the project this touches'
label 'area: reporting' 1d76db 'Part of the project this touches'
label 'area: ci' 1d76db 'Part of the project this touches'
