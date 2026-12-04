#!/usr/bin/env bash
# Tests for .claude/hooks/guard-git-commit.sh (the Claude Code commit guard).
# Runs on Linux, macOS (bash 3.2+), and Windows (Git Bash). Requires jq.
#
# Usage: scripts/tests/guard-git-commit.test.sh
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
guard="$repo_root/.claude/hooks/guard-git-commit.sh"
failures=0
marker="BATCHCTRL_COMMIT_SKILL=1"

# expect <allow|block> <command>
expect() {
  local want="$1" cmd="$2" got
  if jq -n --arg c "$cmd" '{tool_input: {command: $c}}' | bash "$guard" 2>/dev/null; then
    got=allow
  else
    got=block
  fi
  if [[ "$got" == "$want" ]]; then
    echo "ok   $want: $cmd"
  else
    echo "FAIL wanted $want, got $got: $cmd"
    failures=$((failures + 1))
  fi
}

# Not commits
expect allow 'git status'
expect allow 'git log --grep commit'
expect allow 'grep -n commit CLAUDE.md'
# Raw commits are blocked
expect block 'git commit -m "x"'
expect block 'git -C . commit -s -F temp/commit-msg.txt'
expect block 'git -c user.name=x commit -m y'
expect block 'echo hi && git commit -am x'
# Commits through the skill are allowed
expect allow "$marker git commit -s -F temp/commit-msg.txt"
expect allow "grep -n x CLAUDE.md && $marker git commit -s -F temp/commit-msg.txt"
expect allow "$marker git commit -s -F temp/commit-msg.txt && git log -n 1"
# Skipping hooks is blocked even through the skill
expect block "$marker git commit -s --no-verify -F temp/commit-msg.txt"
expect block "$marker git commit -n -s -F temp/commit-msg.txt"

if (( failures > 0 )); then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "all guard-git-commit tests passed"
