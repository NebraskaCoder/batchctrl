#!/usr/bin/env bash
# check.sh: the one check that must pass after every change.
#
# Runs every check (formatting, lints, tests, docs, dependency policy, tooling
# tests), prints a pass/fail summary, and exits non-zero if any check failed.
# It does not stop at the first failure, so one run shows every problem.
# Used locally before each commit and by CI (.github/workflows/ci.yml), so
# "passes locally" and "passes CI" mean the same thing.
#
# Usage: scripts/check.sh            (from any directory)
#
# Requires: rustup (with the toolchain pinned in rust-toolchain.toml), and
# cargo-deny and shellcheck at the versions in scripts/tool-versions.env.
# Runs on Linux, macOS (bash 3.2+), and Windows (Git Bash).

set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

# Tool versions shared with CI: CARGO_DENY_VERSION, SHELLCHECK_VERSION.
# shellcheck source=scripts/tool-versions.env
. scripts/tool-versions.env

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

# list_shell_scripts: prints every tracked file whose first line is a bash
# shebang, so new scripts (with or without a .sh extension) are linted
# automatically.
list_shell_scripts() {
  local file first_line
  git ls-files | while IFS= read -r file; do
    [ -f "$file" ] || continue
    IFS= read -r first_line <"$file" || true
    case "$first_line" in
      '#!/usr/bin/env bash'* | '#!/bin/bash'*) echo "$file" ;;
    esac
  done
}

# lint_shell_scripts: lints every repo shell script with shellcheck.
lint_shell_scripts() {
  local scripts=() file
  while IFS= read -r file; do scripts+=("$file"); done < <(list_shell_scripts)
  echo "${#scripts[@]} scripts"
  # -x: follow sourced files (e.g. scripts/tool-versions.env).
  shellcheck -x "${scripts[@]}"
}

# require_tool <command> <wanted-version> <install-hint>: exits if <command> is
# missing; warns (does not fail) on a different version, since CI runs the
# exact pinned version and has the final say. The installed version is the
# first X.Y.Z number in `<command> --version` (awk, not head, reads all input
# so pipefail never sees a SIGPIPE).
require_tool() {
  local tool="$1" wanted="$2" hint="$3" installed
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "error: $tool not found. Install $tool $wanted:" >&2
    echo "  $hint" >&2
    exit 1
  fi
  installed="$("$tool" --version | grep -Eo '[0-9]+\.[0-9]+\.[0-9]+' | awk 'NR == 1')"
  if [ "$installed" != "$wanted" ]; then
    echo "warning: $tool $installed installed; this repo uses $wanted:" >&2
    echo "  $hint" >&2
  fi
}

# msrv_check: the workspace `rust-version` (MSRV) must equal the major.minor of
# the toolchain pinned in rust-toolchain.toml (roadmap decision), so a
# toolchain bump (e.g. from Dependabot) fails until rust-version follows.
# Patch releases don't change the MSRV, so they are ignored.
msrv_check() {
  local channel msrv
  channel="$(sed -n 's/^channel = "\([0-9]*\.[0-9]*\).*"$/\1/p' rust-toolchain.toml)"
  msrv="$(sed -n 's/^rust-version = "\([0-9]*\.[0-9]*\).*"$/\1/p' Cargo.toml)"
  echo "toolchain $channel, rust-version $msrv"
  if [ -z "$channel" ] || [ "$channel" != "$msrv" ]; then
    echo "error: set rust-version = \"$channel\" in Cargo.toml to match rust-toolchain.toml" >&2
    return 1
  fi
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
require_tool cargo-deny "$CARGO_DENY_VERSION" \
  "cargo install cargo-deny --version $CARGO_DENY_VERSION --locked"
require_tool shellcheck "$SHELLCHECK_VERSION" \
  "see https://github.com/koalaman/shellcheck#installing (e.g. brew/apt install shellcheck)"

# Installs the toolchain pinned in rust-toolchain.toml if missing (a no-op
# otherwise); explicit because rustup's auto-install on first use is deprecated.
# --no-self-update: a check must not upgrade rustup itself.
rustup toolchain install --no-self-update

run_check "MSRV matches toolchain" msrv_check
run_check "Format" cargo fmt --all --check
run_check "Lint (clippy)" cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
run_check "Test" cargo test --workspace --all-features --locked
run_check "Docs" docs_check
run_check "Dependencies (cargo-deny)" cargo deny check
run_check "Shell scripts (shellcheck)" lint_shell_scripts
run_check "Tooling tests" scripts/run-tooling-tests.sh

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
