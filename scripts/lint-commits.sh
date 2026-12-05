#!/usr/bin/env bash
# lint-commits.sh: lint every commit in a range with scripts/commit-msg-lint.sh,
# requiring each commit's Signed-off-by to match its author email (DCO).
#
# Used by CI on every pull request; run it locally before pushing a branch:
#   scripts/lint-commits.sh origin/main HEAD
#
# Usage:
#   scripts/lint-commits.sh [--no-signoff] <base> <head>
#
# Checks the commits in <base>..<head> (reachable from <head>, not <base>).
# Merge commits are rejected: main keeps a linear history, so rebase instead.
# Every commit is checked and all failures are reported, then it exits non-zero
# if any failed. --no-signoff is passed through to commit-msg-lint.sh (CI uses
# it only for pull requests opened by dependabot[bot]).

set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
lint="$repo_root/scripts/commit-msg-lint.sh"

flag=""
if [[ "${1:-}" == "--no-signoff" ]]; then
  flag="--no-signoff"
  shift
fi
base="${1:?usage: lint-commits.sh [--no-signoff] <base> <head>}"
head="${2:?usage: lint-commits.sh [--no-signoff] <base> <head>}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

commits=()
while IFS= read -r sha; do commits+=("$sha"); done \
  < <(git rev-list --reverse "$base..$head")

if (( ${#commits[@]} == 0 )); then
  echo "No commits in $base..$head."
  exit 0
fi

failures=0
for sha in "${commits[@]}"; do
  short="$(git rev-parse --short "$sha")"
  subject="$(git log -1 --format=%s "$sha")"

  # A commit with more than one parent is a merge commit.
  parents="$(git log -1 --format=%P "$sha")"
  if [[ "$parents" == *" "* ]]; then
    echo "FAIL $short $subject"
    echo "  - Merge commits are not allowed; rebase your branch onto main instead." >&2
    failures=$((failures + 1))
    continue
  fi

  git log -1 --format=%B "$sha" > "$work/msg"
  email="$(git log -1 --format=%ae "$sha")"
  if bash "$lint" ${flag:+"$flag"} "$work/msg" "$email"; then
    echo "ok   $short $subject"
  else
    echo "FAIL $short $subject"
    failures=$((failures + 1))
  fi
done

if (( failures > 0 )); then
  echo "$failures of ${#commits[@]} commit(s) failed; see CONTRIBUTING.md#commit-messages." >&2
  echo "Fix messages with 'git rebase -i $base' (reword) and sign off with 'git rebase --signoff $base'." >&2
  exit 1
fi
echo "all ${#commits[@]} commit(s) passed"
