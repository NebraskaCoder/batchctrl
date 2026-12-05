#!/usr/bin/env bash
# commit-msg-lint.sh: validate a commit message against batchctrl's commit rules.
#
# Single source of truth for the commit format. It is used by:
#   - .githooks/commit-msg       (local git hook, every commit)
#   - the `commit` skill         (before committing)
#   - CI                         (every commit in a pull request)
#
# Usage:
#   scripts/commit-msg-lint.sh [--no-signoff] <message-file> [expected-signoff-email]
#
# If an email is given (CI passes the commit author's email), the message must
# contain a Signed-off-by trailer with that email (Developer Certificate of Origin).
#
# --no-signoff skips rule 4 (and the email match). Only for commits by bots
# that cannot certify the DCO; CI uses it solely for pull requests opened by
# dependabot[bot] (decided by the PR author, which a commit cannot fake).
#
# Rules (see CONTRIBUTING.md):
#   1. Header: <type>(<scope>)!: <summary>   scope and "!" are optional
#   2. Header is at most 72 characters; summary does not end with a period
#   3. If there is a body, a blank line separates it from the header
#   4. A "Signed-off-by: Name <email>" trailer is present

set -euo pipefail

readonly TYPES="feat|fix|docs|refactor|test|perf|build|ci|chore|revert|style"
readonly SCOPE_PATTERN="[a-z0-9][a-z0-9-]*"
readonly MAX_HEADER=72

require_signoff=1
if [[ "${1:-}" == "--no-signoff" ]]; then
  require_signoff=0
  shift
fi
msg_file="${1:?usage: commit-msg-lint.sh [--no-signoff] <message-file> [expected-signoff-email]}"
expected_email="${2:-}"

# Drop git comment lines (lines starting with '#') and trailing blank lines.
message="$(grep -v '^#' "$msg_file" | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}')"
# Split lines with parameter expansion, not `printf | head`: under pipefail,
# head exiting early could fail printf with SIGPIPE on a long message.
header="${message%%$'\n'*}"
second_line=""
if [[ "$message" == *$'\n'* ]]; then
  rest="${message#*$'\n'}"
  second_line="${rest%%$'\n'*}"
fi

errors=()

header_regex="^(${TYPES})(\(${SCOPE_PATTERN}\))?!?: [^ ].*$"
if ! [[ "$header" =~ $header_regex ]]; then
  errors+=("Header must look like '<type>(<scope>): <summary>' with type one of: ${TYPES//|/, }. Got: '$header'")
fi

if (( ${#header} > MAX_HEADER )); then
  errors+=("Header is ${#header} characters; the limit is ${MAX_HEADER}.")
fi

if [[ "$header" == *. ]]; then
  errors+=("Header summary must not end with a period.")
fi

if [[ -n "$second_line" ]]; then
  errors+=("Line 2 must be blank (separates the header from the body).")
fi

signoff_regex='^Signed-off-by: .+ <[^>]+>$'
# Here-strings (<<<) instead of `printf | grep -q`: with pipefail, grep -q
# exiting early can fail printf with SIGPIPE and make a match look like a miss.
if (( require_signoff == 0 )); then
  : # Sign-off not required (see --no-signoff above).
elif ! grep -Eq "$signoff_regex" <<<"$message"; then
  errors+=("Missing 'Signed-off-by: Name <email>' trailer. Commit with 'git commit -s' (DCO).")
elif [[ -n "$expected_email" ]] &&
  ! grep -Fq "<${expected_email}>" <<<"$message"; then
  errors+=("No Signed-off-by trailer matches the commit author email <${expected_email}>.")
fi

if (( ${#errors[@]} > 0 )); then
  echo "Commit message rejected:" >&2
  for e in "${errors[@]}"; do echo "  - $e" >&2; done
  echo "See CONTRIBUTING.md#commit-messages for the format." >&2
  exit 1
fi
