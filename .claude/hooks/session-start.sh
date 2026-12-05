#!/usr/bin/env bash
# SessionStart hook: orient a new session. Its stdout is added to Claude's context.
#
# Prints the roadmap's "Start here" section, the newest handoff file (if any),
# and a warning when the repo's git hooks are not enabled in this clone.
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
roadmap="$repo_root/docs/roadmap.md"

if [[ -f "$roadmap" ]]; then
  echo "=== docs/roadmap.md: Start here ==="
  # Print from the "Start here" heading up to (not including) the next "## " heading.
  awk '/^## .*Start here/{p=1; print; next} p && /^## /{exit} p' "$roadmap"
fi

# Handoff names start with a timestamp (YYYY-MM-DD-HHMM), so the glob's sorted
# order puts the newest last. An unmatched glob stays literal; -f filters it out.
latest_handoff=""
for handoff in "$repo_root"/temp/handoffs/*.md; do
  [[ -f "$handoff" ]] && latest_handoff="$handoff"
done
if [[ -n "$latest_handoff" ]]; then
  echo "=== Latest handoff: ${latest_handoff#"$repo_root"/} (read it before starting) ==="
fi

if [[ "$(git -C "$repo_root" config --get core.hooksPath || true)" != ".githooks" ]]; then
  echo "WARNING: git hooks are not enabled. Run: git config core.hooksPath .githooks"
fi
