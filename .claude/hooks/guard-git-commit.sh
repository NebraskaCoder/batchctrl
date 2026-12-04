#!/usr/bin/env bash
# PreToolUse hook (Bash): route every commit through the `commit` skill.
#
# Blocks:
#   - any `git commit` that does not carry the skill's marker
#     (BATCHCTRL_COMMIT_SKILL=1), so commits always get the skill's checks,
#     DCO sign-off, and user approval
#   - skipping git hooks with --no-verify / -n on commit
#
# Exit code 2 blocks the tool call and shows stderr to Claude.
set -euo pipefail

command="$(jq -r '.tool_input.command // empty')"

# Only care about commands that run `git commit`.
if ! grep -Eq '(^|[;&|[:space:]])git([[:space:]]+-[Cc][[:space:]]+[^[:space:]]+|[[:space:]]+-[^[:space:]]+)*[[:space:]]+commit([[:space:]]|$)' <<<"$command"; then
  exit 0
fi

if grep -Eq '(--no-verify|[[:space:]]-n([[:space:]]|$))' <<<"$command"; then
  echo "Blocked: commits must not skip git hooks (--no-verify / -n)." >&2
  exit 2
fi

if ! grep -q 'BATCHCTRL_COMMIT_SKILL=1' <<<"$command"; then
  echo "Blocked: commit through the 'commit' skill (.claude/skills/commit/SKILL.md), not raw git commit." >&2
  exit 2
fi

exit 0
