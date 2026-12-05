#!/usr/bin/env bash
# run-tooling-tests.sh: runs every scripts/tests/*.test.sh and exits non-zero
# if any failed (all run, so one pass shows every failure).
#
# Used by scripts/check.sh and by CI on macOS and Windows (Git Bash).
#
# Usage: scripts/run-tooling-tests.sh            (from any directory)

set -euo pipefail

cd "$(dirname "$0")/.."

status=0
for test_script in scripts/tests/*.test.sh; do
  echo "--- $test_script"
  bash "$test_script" || status=1
done
exit "$status"
