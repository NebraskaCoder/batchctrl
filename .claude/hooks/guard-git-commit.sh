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

# `git [global options] commit`, e.g. `git -C some/dir commit`.
readonly GIT_COMMIT='git([[:space:]]+-[Cc][[:space:]]+[^[:space:]]+|[[:space:]]+-[^[:space:]]+)*[[:space:]]+commit'

# Only care about commands that run `git commit`.
if ! grep -Eq "(^|[;&|[:space:]])${GIT_COMMIT}([[:space:]]|\$)" <<<"$command"; then
  exit 0
fi

# Check for hook-skipping flags only within the commit itself (up to the next ; & or |),
# so flags of other commands on the same line, like `grep -n`, don't count.
commit_part="$(grep -Eo "${GIT_COMMIT}([[:space:]][^;&|]*)?" <<<"$command" || true)"
if grep -Eq '(--no-verify|[[:space:]]-n([[:space:]]|$))' <<<"$commit_part"; then
  echo "Blocked: commits must not skip git hooks (--no-verify / -n)." >&2
  exit 2
fi

if ! grep -q 'BATCHCTRL_COMMIT_SKILL=1' <<<"$command"; then
  echo "Blocked: commit through the 'commit' skill (.claude/skills/commit/SKILL.md), not raw git commit." >&2
  exit 2
fi

exit 0
