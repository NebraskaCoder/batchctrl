#!/usr/bin/env bash
# check.sh: the one check that must pass after every change.
#
# Runs every check (formatting, lints, tests, docs, dependency policy, tooling
# tests), prints a pass/fail summary, and exits non-zero if any check failed.
# It does not stop at the first failure, so one run shows every problem.
# Used locally before each commit and by CI (Block 2), so "passes locally" and
# "passes CI" mean the same thing.
#
# Usage: scripts/check.sh            (from any directory)
#
# Requires: rustup (with the toolchain pinned in rust-toolchain.toml) and
# cargo-deny at the version below. Runs on Linux, macOS (bash 3.2+), and
# Windows (Git Bash).

set -euo pipefail

# cargo-deny version used locally and in CI; bump deliberately (latest stable).
readonly CARGO_DENY_VERSION="0.22.3"

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

names=()
results=()

# run_check <name> <command...>: runs one check, records whether it passed.
run_check() {
  local name="$1"
  shift
  echo
  echo "==> $name"
  names+=("$name")
  if "$@"; then
    results+=("pass")
  else
    results+=("fail")
  fi
}

# run_tooling_tests: runs each scripts/tests/*.test.sh; fails if any fails.
run_tooling_tests() {
  local test_script status=0
  for test_script in scripts/tests/*.test.sh; do
    echo "--- $test_script"
    bash "$test_script" || status=1
  done
  return "$status"
}

# docs_check: builds rustdoc for the workspace, treating doc warnings as errors.
docs_check() {
  RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
}

# Tool preflight: fail early with a fix instead of a confusing error later.
if ! command -v rustup >/dev/null 2>&1; then
  echo "error: rustup not found. Install Rust: https://rustup.rs" >&2
  exit 1
fi
if ! command -v cargo-deny >/dev/null 2>&1; then
  echo "error: cargo-deny not found. Install it with:" >&2
  echo "  cargo install cargo-deny --version $CARGO_DENY_VERSION --locked" >&2
  exit 1
fi
installed_deny="$(cargo-deny --version | awk '{print $2}')"
if [ "$installed_deny" != "$CARGO_DENY_VERSION" ]; then
  echo "warning: cargo-deny $installed_deny installed; this repo uses $CARGO_DENY_VERSION:" >&2
  echo "  cargo install cargo-deny --version $CARGO_DENY_VERSION --locked" >&2
fi

# Installs the toolchain pinned in rust-toolchain.toml if missing (a no-op
# otherwise); explicit because rustup's auto-install on first use is deprecated.
# --no-self-update: a check must not upgrade rustup itself.
rustup toolchain install --no-self-update

run_check "Format" cargo fmt --all --check
run_check "Lint (clippy)" cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
run_check "Test" cargo test --workspace --all-features --locked
run_check "Docs" docs_check
run_check "Dependencies (cargo-deny)" cargo deny check
run_check "Tooling tests" run_tooling_tests

echo
echo "==> Summary"
failed=0
for i in "${!names[@]}"; do
  if [ "${results[$i]}" = "pass" ]; then
    echo "  ✓ ${names[$i]}"
  else
    echo "  ✗ ${names[$i]}"
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  echo
  echo "check.sh: FAILED (see the output above for details)" >&2
  exit 1
fi
echo
echo "check.sh: all checks passed"
