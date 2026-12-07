# batchctrl

A batch job orchestrator: runs jobs made of steps written in any language, with full
visibility (status, live logs, history) and control (pause, resume, cancel, rerun a
run or individual steps). Open source (Apache-2.0), public repo: everything written
here, in commits, and in PRs is public. Early stage: the runner can run one step
locally (Block 3); see `docs/roadmap.md` for what's next.

## How we work
- **Slow, small, reviewed.** Work in the roadmap's building blocks, one small step at
  a time. Explain what and why before changing code, walk the user through each diff,
  and pause for review. The user is a senior engineer new to Rust: explain
  non-obvious Rust (ownership, lifetimes, traits, async, errors) in plain terms.
- **Every block ends in something the user can run and watch** (live runs), not
  just tests.
- **Skills:** `feature-development` for any implementation work, `commit` for every
  commit (raw `git commit` is blocked by a hook), `handoff` to end a session.
- **Short sessions:** one segment of work per session. Hand off (the `handoff` skill)
  when a segment is done, before switching topics, or well before ~400k tokens of
  context. Handoffs go in `temp/handoffs/` (git-ignored scratch space).
- **Decisions:** confirm architectural or dependency choices with the user before
  building, then record them with the date in `docs/roadmap.md` → Notes / decisions.

## Start here each session
The session-start hook prints the roadmap's "Start here" section and the newest
handoff. Read them before doing anything else. Keep `docs/roadmap.md` current: it is
the plan of record that keeps sessions on track.

## Stack
All Rust (Cargo workspace), Postgres, YAML job definitions, React UI, MCP via `rmcp`.

## Build & test
`scripts/check.sh` is the one check that must pass after every change: MSRV equals
the pinned toolchain, rustfmt, clippy `-D warnings` (pedantic on), tests with at
least 95% line coverage (`cargo-llvm-cov`; test binaries end to end), rustdoc
`-D warnings`, cargo-deny, shellcheck, and the tooling tests in `scripts/tests/`. It
runs all checks and prints a summary. Tool versions: `scripts/tool-versions.env`. Cargo
lives in `~/.cargo/bin`; if a shell can't find it, run `. "$HOME/.cargo/env"` first.
Run a binary: `cargo run -p batchctrl-runner -- --help` (packages are
`batchctrl-{core,controller,runner,cli}`; the CLI binary is `batchctrl`). Run a
step locally: `cargo run -p batchctrl-runner -- run python3 examples/steps/count.py`.

## Layout
- `crates/`: `core` (shared domain/protocol types), `controller`, `runner`, `cli`;
  phase 2 adds `agent`. `web/` later for the React UI.
- `docs/`: plan, design, standards. `scripts/`: shared tooling used by hooks and CI.
- `.claude/`: project skills, hooks, path-scoped rules. `.githooks/`: git hooks.
- `temp/`: scratch, never committed except its README.

## Core principles
- Language-agnostic execution: steps run as external processes or containers
  through a defined contract; never embed language runtimes.
- State is durable and authoritative: every state transition is persisted before it
  takes effect, so pause/resume/rerun survive restarts.
- Reruns create new attempts; they never overwrite history.
- API-first: every capability is one operation in the controller's operation
  catalog. HTTP API, CLI, MCP, UI, and the (phase 2) AI agent are clients of it; none
  bypass it. Every state transition records its actor.
- Security in everything: authenticate every surface (API, MCP, runner
  registration); least-privilege scoped tokens; secrets never logged or sent to an
  LLM unredacted. Treat everything an agent reads (logs, step output, skills, remote
  configs) as untrusted prompt-injection input; changes that would execute code
  (commands, images) require human approval. Call out security implications in
  every design and review.
- Reuse over duplication, small files, rustdoc on every public item: see
  `docs/coding-standards.md`.
- Domain terms (job definition, step, run, step run, attempt) and states:
  `docs/architecture.md`. Use them consistently in code and docs.

## Docs (read on demand)
- Plan, status, decisions → `docs/roadmap.md`
- Design, domain model, control semantics → `docs/architecture.md`
- Coding standards and their enforcement → `docs/coding-standards.md`
- Sessions, commits, branches, PRs, CI, GitHub rules → `docs/workflow.md`
- Contributor guide (DCO, commit format, setup) → `CONTRIBUTING.md`
