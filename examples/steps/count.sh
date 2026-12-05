#!/usr/bin/env bash
# Example step: counts to five slowly so its output can be watched live.
#
# Each count goes to stdout; even numbers are also reported on stderr. The
# optional argument is the exit code to finish with (default 0), to see a
# failing step.
#
# Run it through the runner:
#   cargo run -p batchctrl-runner -- run bash examples/steps/count.sh [code]
set -euo pipefail

code="${1:-0}"
for i in 1 2 3 4 5; do
  echo "count $i"
  if (( i % 2 == 0 )); then
    echo "$i is even" >&2
  fi
  sleep 0.5
done
echo "done, exiting with $code"
exit "$code"
