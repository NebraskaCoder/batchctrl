#!/usr/bin/env bash
# Tests for scripts/check-ff-signed.sh against a throwaway git repository. Runs
# on Linux, macOS (bash 3.2+), and Windows (Git Bash). CI runs this on all three.
#
# Signed commits use throwaway SSH keys (git's gpg.format=ssh) instead of GPG:
# ssh-keygen ships everywhere these tests run, and git reports a good SSH
# signature as "G" just like a good GPG one. Only the "trusted" key is in the
# allowed-signers file, so commits signed by the "stranger" key show as "U".
#
# Usage: scripts/tests/check-ff-signed.test.sh
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
check="$repo_root/scripts/check-ff-signed.sh"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
repo="$work/repo"
mkdir "$repo"

failures=0

for name in trusted stranger; do
  ssh-keygen -q -t ed25519 -N "" -C "$name" -f "$work/$name"
done
echo "ada@example.com namespaces=\"git\" $(cat "$work/trusted.pub")" \
  > "$work/allowed_signers"

# g <args...>: git in the throwaway repo, isolated from the user's git config
# (hooks, signing, identity) so results don't depend on the machine.
g() {
  git -C "$repo" -c core.hooksPath=/dev/null -c commit.gpgsign=false \
    -c user.name="Ada Lovelace" -c user.email="ada@example.com" \
    -c gpg.format=ssh -c gpg.ssh.allowedSignersFile="$work/allowed_signers" "$@"
}

# commit <message> [trusted|stranger]: makes an empty commit, signed with that
# key if one is given, unsigned otherwise.
commit() {
  local message="$1" key="${2:-}"
  if [[ -n "$key" ]]; then
    g -c user.signingkey="$work/$key" commit -q --allow-empty -S -m "$message"
  else
    g commit -q --allow-empty -m "$message"
  fi
}

# expect <pass|fail> <name> <args...>: runs check-ff-signed.sh in the repo with
# the same signature settings as g.
expect() {
  local want="$1" name="$2" got
  shift 2
  if (cd "$repo" && GIT_CONFIG_COUNT=2 \
      GIT_CONFIG_KEY_0=gpg.format GIT_CONFIG_VALUE_0=ssh \
      GIT_CONFIG_KEY_1=gpg.ssh.allowedSignersFile \
      GIT_CONFIG_VALUE_1="$work/allowed_signers" \
      bash "$check" "$@") >/dev/null 2>&1; then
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

g init -q -b main
commit "chore: initial commit"
g tag base

# Signed by the trusted key only.
commit "feat: one" trusted
commit "feat: two" trusted
g tag signed
expect pass "every commit signed by a trusted key" base signed

# An unsigned commit on top.
commit "feat: three"
g tag unsigned
expect fail "one commit unsigned" base unsigned

# A commit signed by a key git does not trust.
g reset -q --hard signed
commit "feat: four" stranger
g tag stranger
expect fail "one commit signed by an untrusted key" base stranger

# Base moved on: the head no longer fast-forwards it.
g switch -q -c diverged base
commit "fix: elsewhere" trusted
expect fail "base is not an ancestor of head" diverged signed

# Nothing to merge.
expect fail "empty range" signed signed

# Missing arguments.
expect fail "no arguments"
expect fail "head missing" base

if (( failures > 0 )); then
  echo "$failures check-ff-signed test(s) failed."
  exit 1
fi
echo "All check-ff-signed tests passed."
