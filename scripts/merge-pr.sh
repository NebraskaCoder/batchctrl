#!/usr/bin/env bash
# merge-pr.sh: merge one of the maintainer's pull requests by fast-forwarding
# main to the PR's signed head commit.
#
# GitHub's "Rebase and merge" re-creates every commit, which drops their GPG
# signatures. Pushing the PR head itself keeps the exact signed commits; GitHub
# then marks the PR merged. The ruleset on main still applies to the push, so
# it is rejected unless that commit passed every required check.
#
# Pull requests from forks are not merged this way: use "Rebase and merge".
#
# Usage:
#   scripts/merge-pr.sh <pr-number> [--yes]
#
# Steps, stopping at the first failure: the PR is open, targets main, and is not
# from a fork; every required check passed; the fetched PR head matches the
# commit GitHub reports; scripts/check-ff-signed.sh passes for origin/main..head;
# the maintainer confirms (--yes skips the prompt); push that commit to main;
# wait for GitHub to show the PR as merged. Needs `gh` signed in and a remote
# named origin.

set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
usage="usage: merge-pr.sh <pr-number> [--yes]"

pr="${1:?$usage}"
yes=false
if [[ "${2:-}" == "--yes" ]]; then
  yes=true
elif [[ -n "${2:-}" ]]; then
  echo "$usage" >&2
  exit 2
fi
if [[ ! "$pr" =~ ^[0-9]+$ ]]; then
  echo "Not a PR number: $pr" >&2
  exit 2
fi

# fail <message>: print to stderr and stop.
fail() {
  echo "merge-pr: $1" >&2
  exit 1
}

# pr_field <jq expression>: one field of the PR, via gh.
pr_field() {
  gh pr view "$pr" --json state,baseRefName,headRefOid,isCrossRepository,title \
    --jq "$1"
}

echo "==> PR #$pr: $(pr_field .title)"
[[ "$(pr_field .state)" == "OPEN" ]] || fail "PR #$pr is not open."
[[ "$(pr_field .baseRefName)" == "main" ]] || fail "PR #$pr does not target main."
[[ "$(pr_field .isCrossRepository)" == "false" ]] ||
  fail "PR #$pr is from a fork: merge it with \"Rebase and merge\" on GitHub."
head_sha="$(pr_field .headRefOid)"

echo "==> Required checks"
# Exits non-zero if any required check failed or is still pending.
gh pr checks "$pr" --required || fail "not every required check has passed."

echo "==> Fetching main and the PR head"
# The PR head goes to its own ref: with two refspecs, FETCH_HEAD's first line
# is main's, not the PR's.
pr_ref="refs/remotes/origin/pr/$pr"
git -C "$repo_root" fetch --quiet --no-tags origin \
  "+refs/heads/main:refs/remotes/origin/main" "+refs/pull/$pr/head:$pr_ref"
fetched_sha="$(git -C "$repo_root" rev-parse "$pr_ref")"
[[ "$fetched_sha" == "$head_sha" ]] ||
  fail "fetched head $fetched_sha is not GitHub's $head_sha (pushed meanwhile?)."

echo "==> Signatures and fast-forward"
(cd "$repo_root" && bash scripts/check-ff-signed.sh origin/main "$head_sha") ||
  fail "PR #$pr cannot be merged as a signed fast-forward."

if [[ "$yes" != true ]]; then
  [[ -t 0 ]] || fail "no terminal to confirm on; rerun with --yes."
  read -r -p "Push $head_sha to main (merges PR #$pr)? [y/N] " answer
  [[ "$answer" == [yY] ]] || fail "not confirmed; nothing pushed."
fi

echo "==> Pushing $head_sha to main"
git -C "$repo_root" push origin "$head_sha:refs/heads/main"

# GitHub marks the PR merged a moment after the push lands.
for _ in $(seq 15); do
  if [[ "$(pr_field .state)" == "MERGED" ]]; then
    echo "PR #$pr is merged."
    exit 0
  fi
  sleep 2
done
fail "pushed, but PR #$pr does not show as merged yet; check it on GitHub."
