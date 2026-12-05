#!/usr/bin/env python3
"""Example step: counts to five slowly so its output can be watched live.

Each count goes to stdout; even numbers are also reported on stderr. The
optional argument is the exit code to finish with (default 0), to see a
failing step.

Run it through the runner:
    cargo run -p batchctrl-runner -- run python3 examples/steps/count.py [code]
"""

import sys
import time

for i in range(1, 6):
    print(f"count {i}", flush=True)
    if i % 2 == 0:
        print(f"{i} is even", file=sys.stderr, flush=True)
    time.sleep(0.5)

code = int(sys.argv[1]) if len(sys.argv) > 1 else 0
print(f"done, exiting with {code}", flush=True)
sys.exit(code)
