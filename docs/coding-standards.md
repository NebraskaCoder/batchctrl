# Coding standards

How code in batchctrl is written. Where a rule can be enforced by a tool (compiler
lints, Clippy, rustfmt, CI, SonarQube Cloud), it is, and this document explains why.
Frontend (TypeScript/React) standards will be added when the web UI starts.

## Contents
1. Documentation
2. File and module size
3. Reuse and duplication
4. Errors and panics
5. Security
6. Async and concurrency
7. Logging
8. Testing
9. Dependencies
10. Formatting and naming
11. Enforcement summary

## 1. Documentation
Rust's equivalent of JSDoc is **rustdoc**: `///` comments on items and `//!` comments
at the top of a crate (`lib.rs`/`main.rs`) or module file. `cargo doc` renders them
as HTML, and code blocks in them run as tests ("doctests").

Rules:
- **Every public item is documented**: crates, modules, structs, enums and their
  variants, public fields, traits, functions and methods, constants, statics, type
  aliases, and macros. Enforced by the `missing_docs` lint (denied).
- **Every module has a `//!` header** saying what the module is for and how it fits
  into the crate.
- Doc comments explain **purpose, behavior, and contracts**, not a restatement of the
  name. First line: one-sentence summary. Then details as needed.
- Use the standard sections where they apply:
  - `# Errors`: when and why a function returns `Err` (Clippy `missing_errors_doc`)
  - `# Panics`: if a function can panic (Clippy `missing_panics_doc`)
  - `# Examples`: a short doctest for non-trivial public APIs
- Link related items with intra-doc links (`[`RunState`]`); broken links are errors.
- Private items: document when the purpose isn't obvious. Inline `//` comments
  explain *why* (intent, trade-offs, gotchas), never *what* the next line does.
- Comments and docs describe the code as it is. No project history or planning in
  code, config, or scripts: no decision dates, no roadmap block numbers, no
  "see `docs/roadmap.md`". Say what is missing and why ("until the runner link has
  TLS"), not when it is scheduled; the roadmap tracks that.

```rust
//! Runner-side execution of a single step attempt.

/// Outcome of one step attempt, reported back to the controller.
pub enum AttemptOutcome {
    /// The step's process exited with status 0.
    Succeeded,
    /// The step's process exited with a non-zero status.
    Failed {
        /// The process exit code, if the OS reported one.
        exit_code: Option<i32>,
    },
}

/// Starts the step's process and streams its output until it exits.
///
/// # Errors
/// Returns [`ExecError::Spawn`] if the process cannot be started, for example
/// when the command is not found on the runner host.
pub async fn run_attempt(spec: &StepSpec) -> Result<AttemptOutcome, ExecError> {
    // ...
}
```

## 2. File and module size
Small files are easier to review, reuse, and test.
- One concept per module. Aim for well under ~300 lines per file; treat 300 as a
  signal to split, not a target.
- Functions do one thing; if a function needs section comments, it probably wants
  to be several functions.
- Split as a file grows, not after. A module with submodules is a `foo.rs` file
  plus a `foo/` directory (`foo/bar.rs`, ...); don't use the older `foo/mod.rs`
  form.
- **Thin crate roots.** `lib.rs` holds the crate docs, `mod` declarations, and
  `pub use` re-exports that give users short paths (`batchctrl_core::RunState`),
  much like an `index.ts`. No logic lives there.
- **Thin `main.rs`.** A binary's `main.rs` parses arguments and calls into modules
  (the crate's own modules or its library); the logic lives where it can be tested.
- **Helpers are named for what they do** (`redact.rs`, `backoff.rs`), never a
  catch-all `utils.rs` or `helpers.rs`, which grow into dumping grounds. A `util/`
  directory of small single-purpose files is acceptable. Helpers needed by more
  than one crate go in `core` (see §3).
- Large test suites go in a sibling `tests.rs` submodule or `crates/<crate>/tests/`,
  so tests don't inflate the source file.

## 3. Reuse and duplication
Duplicated logic drifts apart and doubles the places bugs hide.
- **Search before writing.** Check `core` and existing modules for a type or helper
  that already does the job; extend it rather than writing a near-copy.
- **Extract on the second use.** When the same logic is needed in a second place,
  move it into a shared module (in `core` if more than one crate needs it).
- Domain and protocol types (jobs, steps, runs, attempts, states, events, errors
  shared across crates) live in `core`, defined once.
- The same principle applies to tooling: CI and hooks call `scripts/` rather than
  duplicating logic.
- SonarQube Cloud's duplication check backs this up in CI.

## 4. Errors and panics
- Library code returns `Result` with typed errors (`thiserror` enums). Each error
  variant says what went wrong and carries the context needed to act on it.
- Binaries (`controller`, `runner`, `cli` mains) may use `anyhow` at the outermost
  layer to add context and report errors.
- No `unwrap()`, `expect()`, `panic!`, `todo!`, `unimplemented!` outside tests
  (Clippy lints denied). If something truly can't fail, prove it with the type system
  or document it and handle it anyway.
- Propagate with `?`; don't swallow errors. An ignored `Result` needs a comment
  explaining why it's safe.

## 5. Security
Security is a design requirement for every change (see `CLAUDE.md`).
- `unsafe` is forbidden (`unsafe_code = "forbid"`).
- **Validate external input at the boundary:** API requests, job definitions,
  runner messages, config files. Use typed deserialization with
  `#[serde(deny_unknown_fields)]` on configuration and definitions.
- **Secrets:** wrap secret values in the `core` secret type, whose `Debug`/`Display`
  print `[redacted]`. Never log, print, or include secrets in errors, events, or
  anything sent to an LLM.
- **SQL:** only parameterized queries via `sqlx`; never build SQL with string
  formatting.
- **Processes:** spawn with an argument vector (`Command::new(prog).args(...)`), never
  by concatenating a shell string, so arguments can't be interpreted as shell syntax.
- **Least privilege:** each operation declares the scope it requires; check it in
  one place (the operation catalog), not ad hoc.
- **Untrusted text for agents:** logs, step output, skills, and remote configs are
  untrusted. Code that feeds them to an LLM must keep them clearly separated from
  instructions.
- Dependencies are checked for known vulnerabilities and license compatibility
  (`cargo-deny`) in CI.

## 6. Async and concurrency
- Runtime: `tokio`.
- Never block inside async code (no `std::thread::sleep`, blocking file or network
  calls); use async APIs or `spawn_blocking`.
- Use bounded channels so slow consumers apply backpressure instead of growing
  memory without limit.
- Shutdown and cancellation are explicit (cancellation tokens), because pause,
  cancel, and restart are core features.

## 7. Logging
- Use `tracing` with structured fields (`info!(run_id = %id, "run queued")`), not
  string formatting of values.
- Levels: `error` (needs attention), `warn` (unexpected but handled), `info`
  (lifecycle events), `debug`/`trace` (diagnostics).
- Libraries don't print to stdout/stderr; only binaries and the CLI produce output.

## 8. Testing
- Every behavior change comes with tests. Bug fixes start with a failing test.
- Unit tests next to the code (`#[cfg(test)] mod tests`, or `tests.rs` when large);
  integration tests in `crates/<crate>/tests/`.
- Tests are deterministic: no sleeps for timing, no network beyond local test
  services, no reliance on test order.
- Coverage is measured (`cargo-llvm-cov`, LCOV) and reported to SonarQube Cloud.
  The workspace keeps **at least 95% line coverage**: `scripts/check.sh` fails
  below it, locally and in CI. Test binaries end to end (run them from
  integration tests via `CARGO_BIN_EXE_<name>`), not only their library code.
  SonarQube Cloud's quality gate also requires 95% coverage on each PR's new
  code. 95% is the floor, not the goal: cover error paths and edge cases and
  aim as high as is practical.

## 9. Dependencies
- Versions are declared once in the root `Cargo.toml` `[workspace.dependencies]`;
  crates use `dep = { workspace = true }`.
- Prefer well-maintained, widely used crates. Adding a new dependency is a decision
  for the maintainer: say what it's for and what alternatives exist.
- Enable only the features needed.
- **Use the current release.** A new dependency (crate, npm package, GitHub Action,
  tool) starts at its latest stable release, checked in its registry when it is
  added, never a version recalled from memory or copied from an old example.
  Pre-releases (alpha, beta, RC) only with a concrete need and the maintainer's
  approval of that specific version.

## 10. Formatting and naming
- `rustfmt` with the repo's `rustfmt.toml`; a Claude Code hook formats each `.rs`
  file after edits, and CI checks `cargo fmt --check`.
- Naming follows the Rust API Guidelines
  (https://rust-lang.github.io/api-guidelines/naming.html).
- Use the domain terms from `docs/architecture.md` (job definition, step, run, step
  run, attempt) exactly and consistently.

## 11. Enforcement summary
| Rule | Enforced by |
|---|---|
| Public items documented | `missing_docs` lint (deny), `cargo doc` with `-D warnings` |
| `# Errors` / `# Panics` sections | Clippy `missing_errors_doc`, `missing_panics_doc` |
| No `unsafe` | `unsafe_code = "forbid"` |
| No `unwrap`/`expect`/`panic`/`todo` outside tests | Clippy lints (deny) |
| Formatting | rustfmt hook, `cargo fmt --check` in CI |
| Lints | `cargo clippy --all-targets -- -D warnings` |
| Vulnerable or incompatible dependencies | `cargo-deny` in CI |
| Duplication, complexity, coverage | SonarQube Cloud quality gate |
| MSRV (`rust-version`) equals the pinned toolchain | `check.sh` (major.minor) |
| Shell script correctness | `shellcheck` over every repo bash script (`check.sh`) |
| Commit format and DCO sign-off | `scripts/commit-msg-lint.sh` (git hook + CI) |

The lint configuration lives in the root `Cargo.toml` (`[workspace.lints]`).
Judgment rules (file size, reuse, explaining *why*) are checked in review.
