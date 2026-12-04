#!/usr/bin/env bash
# PostToolUse hook (Edit|Write|MultiEdit): format an edited Rust file with rustfmt.
#
# Does nothing for non-Rust files or when rustfmt is not installed yet.
# rustfmt reads the repo's rustfmt.toml (edition and style).
# On a formatting failure (usually a syntax error) exit 2 shows the error to Claude.
set -euo pipefail

file="$(jq -r '.tool_input.file_path // empty')"

[[ "$file" == *.rs ]] || exit 0
[[ -f "$file" ]] || exit 0
command -v rustfmt >/dev/null 2>&1 || exit 0

if ! output="$(rustfmt "$file" 2>&1)"; then
  echo "rustfmt failed on $file:" >&2
  echo "$output" >&2
  exit 2
fi
