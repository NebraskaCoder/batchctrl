#!/usr/bin/env bash
# Tests for scripts/commit-msg-lint.sh. Runs on Linux, macOS (bash 3.2+), and
# Windows (Git Bash). CI runs this on all three.
#
# Usage: scripts/tests/commit-msg-lint.test.sh
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
lint="$repo_root/scripts/commit-msg-lint.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

failures=0
signoff="Signed-off-by: Ada Lovelace <ada@example.com>"

# expect <pass|fail> <name> <message> [expected-email] [flag]
expect() {
  local want="$1" name="$2" message="$3" email="${4:-}" flag="${5:-}" got
  printf '%b' "$message" > "$work/msg"
  if bash "$lint" ${flag:+"$flag"} "$work/msg" ${email:+"$email"} 2>/dev/null; then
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

expect pass "header, body, sign-off"      "feat(runner): stream step logs live\n\nWhy it matters.\n\n$signoff\n"
expect pass "header and sign-off only"    "docs: add readme\n\n$signoff\n"
expect pass "breaking change marker"      "feat(core)!: rename state enum\n\n$signoff\n"
expect pass "git comment lines ignored"   "fix: handle empty log\n\n$signoff\n# comment\n\n"
expect pass "sign-off matches author"     "fix: handle empty log\n\n$signoff\n" "ada@example.com"
expect fail "sign-off email mismatch"     "fix: handle empty log\n\n$signoff\n" "eve@example.com"
expect fail "missing sign-off"            "fix: handle empty log\n"
expect fail "unknown type"                "feature: add thing\n\n$signoff\n"
expect fail "summary ends with period"    "fix: handle empty log.\n\n$signoff\n"
expect fail "no blank line after header"  "fix: handle empty log\nbody\n\n$signoff\n"
expect fail "uppercase scope"             "fix(Core): handle empty log\n\n$signoff\n"
expect fail "header over 72 characters"   "fix: $(printf 'a%.0s' $(seq 1 80))\n\n$signoff\n"
expect pass "--no-signoff: no trailer"    "build(deps): bump clap\n" "" --no-signoff
expect pass "--no-signoff: ignores email" "build(deps): bump clap\n" "eve@example.com" --no-signoff
expect fail "--no-signoff: header linted" "Bump clap from 4.6.9 to 4.6.10\n" "" --no-signoff

if (( failures > 0 )); then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "all commit-msg-lint tests passed"
