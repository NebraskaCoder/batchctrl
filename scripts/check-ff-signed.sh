#!/usr/bin/env bash
# check-ff-signed.sh: check that <head> can land on <base> as a fast-forward
# made only of commits with good signatures.
#
# Used by scripts/merge-pr.sh before it pushes a PR head to main; run it by hand
# to check a branch:
#   scripts/check-ff-signed.sh origin/main HEAD
#
# Usage:
#   scripts/check-ff-signed.sh <base> <head>
#
# Fails if <base> is not an ancestor of <head> (not a fast-forward), if
# <base>..<head> has no commits, or if any commit in it lacks a good signature
# (git's %G? is not "G": unsigned, bad, or from a key git does not trust).
# Every commit is checked and all failures are reported before it exits.

set -euo pipefail

base="${1:?usage: check-ff-signed.sh <base> <head>}"
head="${2:?usage: check-ff-signed.sh <base> <head>}"

if ! git merge-base --is-ancestor "$base" "$head"; then
  echo "Not a fast-forward: $base is not an ancestor of $head (rebase first)." >&2
  exit 1
fi

# One line per commit: "<short sha> <signature status> <subject>".
lines=()
while IFS= read -r line; do lines+=("$line"); done \
  < <(git log --reverse --format='%h %G? %s' "$base..$head")

if (( ${#lines[@]} == 0 )); then
  echo "No commits in $base..$head: nothing to merge." >&2
  exit 1
fi

failures=0
for line in "${lines[@]}"; do
  read -r sha status subject <<< "$line"
  if [[ "$status" == "G" ]]; then
    echo "ok   $sha $subject"
  else
    echo "FAIL $sha $subject (signature status $status, want G)"
    failures=$((failures + 1))
  fi
done

if (( failures > 0 )); then
  echo "$failures of ${#lines[@]} commit(s) lack a good signature." >&2
  exit 1
fi
echo "All ${#lines[@]} commit(s) are signed and fast-forward $base."
