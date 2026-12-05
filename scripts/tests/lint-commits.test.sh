#!/usr/bin/env bash
# Tests for scripts/lint-commits.sh against a throwaway git repository. Runs on
# Linux, macOS (bash 3.2+), and Windows (Git Bash). CI runs this on all three.
#
# Usage: scripts/tests/lint-commits.test.sh
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
lint_commits="$repo_root/scripts/lint-commits.sh"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

failures=0

# g <args...>: git in the throwaway repo, isolated from the user's git config
# (hooks, signing, identity) so results don't depend on the machine.
g() {
  git -C "$work" -c core.hooksPath=/dev/null -c commit.gpgsign=false \
    -c user.name="Ada Lovelace" -c user.email="ada@example.com" "$@"
}

# commit <message> [author]: makes an empty commit with that message.
commit() {
  local message="$1" author="${2:-Ada Lovelace <ada@example.com>}"
  g commit -q --allow-empty --author="$author" -m "$message"
}

# expect <pass|fail> <name> <args...>: runs lint-commits.sh in the repo.
expect() {
  local want="$1" name="$2" got
  shift 2
  if (cd "$work" && bash "$lint_commits" "$@") >/dev/null 2>&1; then
    got=pass
  else
    got=fail
  fi
  if [[ "$got" == "$want" ]]; then
    echo "ok   $name"
  else
    echo "FAIL $name (wanted $want, got $got)"
    failures=$((failures + 1))
  fi
}

ada="Signed-off-by: Ada Lovelace <ada@example.com>"

g init -q -b main
commit "chore: initial commit

$ada"
g tag base

# Good commits only.
commit "feat(runner): stream logs

$ada"
commit "docs: explain streaming

$ada"
g tag good
expect pass "signed-off, well-formed commits" base good
expect pass "empty range"                     good good

# A bad header after the good commits.
commit "Add stuff

$ada"
g tag bad-header
expect fail "bad header fails the range" base bad-header

# Sign-off that does not match the author (DCO).
g checkout -q -b mismatch good
commit "fix: handle empty log

$ada" "Eve <eve@example.com>"
expect fail "sign-off email differs from author" good mismatch

# No sign-off: fails, unless --no-signoff (Dependabot PRs).
g checkout -q -b bot good
commit "build(deps): bump clap from 4.6.9 to 4.6.10" \
  "dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>"
expect fail "missing sign-off"                good bot
expect pass "missing sign-off, --no-signoff"  --no-signoff good bot

# A merge commit is rejected even when every commit, merge included, would
# otherwise pass (the merged side branch is valid too).
g checkout -q -b side good
commit "test: add a side case

$ada"
g checkout -q -b merged good
commit "test: add a case

$ada"
expect pass "linear valid branch (control)" good merged
g merge -q --no-ff side -m "chore: merge side

$ada"
expect pass "merged side branch alone is valid" good side
expect fail "merge commit rejected" good merged

if (( failures > 0 )); then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "all lint-commits tests passed"
