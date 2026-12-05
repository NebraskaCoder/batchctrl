#!/usr/bin/env bash
# apply-ruleset.sh: create or update the GitHub ruleset that protects main,
# from the checked-in definition in .github/rulesets/main.json.
#
# The JSON is the source of truth, so changes to repo protection are reviewed
# in a PR like any other change; rerunning this script is always safe.
#
# What main.json enforces (docs/workflow.md, "GitHub repository rules"):
#   - no deletion of main and no force pushes (non_fast_forward)
#   - linear history; every change through a pull request, rebase merge only
#   - 0 required approvals while there is a single maintainer; open review
#     threads must be resolved before merging
#   - required status checks: CI (check.sh, tooling tests on macOS and
#     Windows, the runner build + tests on Windows) and commit lint + DCO, tied to the GitHub Actions app
#     (integration_id 15368), plus the SonarQube Cloud quality gate
#     ("SonarCloud Code Analysis"), tied to the SonarQube Cloud app (12526).
#     So a commit status from anywhere else cannot satisfy them. Fork PRs get
#     no SonarQube analysis (no OIDC token), so they can't pass the gate yet. Branches need not be up to date with main before merging
#     (strict policy off): rebase merging replays the commits anyway, and
#     main runs CI again after every merge.
#   - no bypass actors: the rules apply to admins too
#
# Usage: scripts/apply-ruleset.sh [owner/repo]   (default: this repo's origin)
# Requires: gh (authenticated with admin rights on the repo) and jq.

set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
definition="$repo_root/.github/rulesets/main.json"

repo="${1:-$(gh repo view --json nameWithOwner --jq .nameWithOwner)}"
name="$(jq -r .name "$definition")"

existing_id="$(gh api "repos/$repo/rulesets" \
  --jq ".[] | select(.name == \"$name\") | .id")"

if [[ -n "$existing_id" ]]; then
  echo "Updating ruleset '$name' (id $existing_id) on $repo"
  gh api -X PUT "repos/$repo/rulesets/$existing_id" --input "$definition" >/dev/null
else
  echo "Creating ruleset '$name' on $repo"
  gh api -X POST "repos/$repo/rulesets" --input "$definition" >/dev/null
fi

gh api "repos/$repo/rulesets" --jq ".[] | select(.name == \"$name\") |
  \"Ruleset '\(.name)': id \(.id), enforcement \(.enforcement)\""
