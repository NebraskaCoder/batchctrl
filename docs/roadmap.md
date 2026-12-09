# Roadmap & status

> Living document. At the end of each session, update: move shipped items to Done,
> note decisions, adjust next steps.

## ▶ Start here (next session)
**Block 4 — Controller ↔ runner link**, in progress on branch
`feat/controller-runner-link`, draft PR #8 (4.1–4.4 done).
Next: **step 4.5b** (runner receives and runs dispatched steps; 4.5a done), using the `feature-development` skill. Then 4.6. Merge with
`scripts/merge-pr.sh <pr>` when the block is done (see `docs/workflow.md`).

## Done
- [x] Project memory scaffolded (`CLAUDE.md`, `docs/`) — 2026-10-11
- [x] Stack and phase-1 design decided (Rust, YAML, Postgres, API-first) — 2026-12-03
- [x] Repo conventions: license, README, coding standards, workflow, contributor
  guide, Claude Code skills/hooks/rules, commit linter + git hook — 2026-12-04
- [x] **Block 1: Workspace + local tooling** — Rust 1.100.1 pinned, Cargo workspace
  (`batchctrl-{core,controller,runner,cli}`), workspace lints, `deny.toml`,
  `scripts/check.sh` — 2026-12-04
- [x] **Block 2: GitHub + CI + quality gates** — public repo, CI (`check.sh`,
  tooling tests on macOS/Windows), commit lint + DCO, Dependabot, SonarQube Cloud
  (secretless), ruleset on `main`, `SECURITY.md` — 2026-12-04
- [x] Signed merges: `scripts/merge-pr.sh` fast-forwards `main` to the
  maintainer's signed PR head (`scripts/check-ff-signed.sh` + test); documented
  in `docs/workflow.md` and `CONTRIBUTING.md` — 2026-12-04
- [x] **Block 3: Runner runs one step locally** — `core` step types, length-capped
  line reader, `Executor` trait + `ProcessExecutor`, `batchctrl-runner run`, example
  steps, Windows build + tests in CI — 2026-12-04

## Phase 1: building blocks (one at a time, each ends in something visible)
Each block is small enough to review in one sitting and ends with a demo you can run
and watch. Order may change as decisions pivot. Before starting a block, write its
step checklist under it (see `feature-development` skill).

1. [x] **Workspace + local tooling.** Install Rust (rustup); `rust-toolchain.toml`;
   Cargo workspace in `crates/` (`core`, `controller`, `runner`, `cli`) with crate
   docs; `[workspace.lints]` per `docs/coding-standards.md`; `rustfmt.toml`;
   `deny.toml` (cargo-deny); `scripts/check.sh` as the one check.
   *See:* `scripts/check.sh` passes; `cargo run -p batchctrl-runner -- --help`;
   `cargo doc --open`.

   **Steps** (approved 2026-12-04):
   - [x] 1.1 Install Rust with `rustup` (stable toolchain, `rustfmt`, `clippy`).
     Machine setup only, nothing to commit. *See:* `cargo --version`.
   - [x] 1.2 `rust-toolchain.toml` (pinned stable version + components) and
     `rustfmt.toml` (edition 2024). *See:* `rustup show` picks up the pin.
   - [x] 1.3 Root `Cargo.toml` workspace: `[workspace.package]` (edition 2024,
     license, repository, `rust-version`), `[workspace.lints]` per
     `docs/coding-standards.md` §11, `[workspace.dependencies]`; first member
     `crates/core` (library, crate docs only). *See:* `cargo build`, `cargo doc --open`.
   - [x] 1.4 Binary crates `crates/controller`, `crates/runner`, `crates/cli`, each
     with crate docs and a minimal `--help` (argument parsing via `clap`).
     *See:* `cargo run -p batchctrl-runner -- --help`.
   - [x] 1.5 `deny.toml` for `cargo-deny` (advisories, licenses compatible with
     Apache-2.0, banned/duplicate crates, crates.io only). *See:* `cargo deny check`.
   - [x] 1.6 `scripts/check.sh`: fmt check, clippy `-D warnings`, tests, docs with
     `-D warnings`, cargo-deny, tooling tests. *See:* it passes; break a rule, it fails.
   - [x] 1.7 Docs: `CLAUDE.md` Build & test, `CONTRIBUTING.md` setup, roadmap → Done,
     "Start here" → Block 2. Demo.
2. [x] **GitHub + CI + quality gates.** Create the public repo and push (history
   reviewed first; remove the duplicate `Signed-off-by` trailers in commits made
   before the commit-skill fix, a message-only rewrite). GitHub Actions:
   `scripts/check.sh`; commit lint + DCO on every PR commit; tooling tests on
   Linux/macOS/Windows; SonarQube Cloud (`cargo sonar-scanner`, Clippy JSON via
   `sonar.rust.clippyReport.reportPaths`, LCOV coverage via `cargo-llvm-cov` and
   `sonar.rust.lcov.reportPaths`). Branch ruleset on `main` (see
   `docs/workflow.md`); rebase merging only; Dependabot. Delete the local
   `backup/pre-rewrite` branch before the first push. From Block 3 on, CI also
   builds the runner for Windows.
   *See:* a PR showing all checks and the SonarQube quality gate.

   **Steps** (approved 2026-12-04):
   - [x] 2.1 History review before going public: message-only rewrite so every
     commit has one `Signed-off-by`, last (six had a duplicate, eight had it before
     `Co-Authored-By`), verify every tree is unchanged, scan all history for secrets/private notes/emails, delete
     `backup/pre-rewrite`. *See:* each commit has one `Signed-off-by`, last.
   - [x] 2.2 Single source for tool versions: `scripts/tool-versions.env`
     (cargo-deny, later cargo-llvm-cov), read by `check.sh`, CI, and referenced
     from `CONTRIBUTING.md`. Add `shellcheck` over all repo shell scripts to
     `check.sh`. *See:* `check.sh` still passes; a bad script fails it.
   - [x] 2.3 CI workflow (`.github/workflows/ci.yml`): `check.sh` on Linux (pinned
     toolchain via `rustup toolchain install`, cargo caching); tooling tests on
     Linux, macOS, Windows. Actions pinned to SHAs, `permissions: contents: read`.
     (First real run: step 2.6.)
   - [x] 2.4 Commit-lint + DCO workflow: every PR commit through
     `scripts/commit-msg-lint.sh`, `Signed-off-by` must match the author.
   - [x] 2.5 Dependabot (`cargo`, `github-actions`, `rust-toolchain`), weekly,
     grouped, Conventional-Commit prefixes; `check.sh` checks MSRV = toolchain.
   - [x] 2.6 Create the public GitHub repo and push `main` (your go-ahead first);
     repo settings: rebase merging only, auto-delete merged branches.
     *See:* CI runs green on `main` on GitHub.
   - [x] 2.7 SonarQube Cloud (secretless OIDC, no stored token):
     `sonar-project.properties`, CI job with Clippy JSON + LCOV via
     `cargo-llvm-cov`, official scan action. Quality gate added to the ruleset.
     *See:* the PR shows all checks and the quality gate.
   - [x] 2.8 Ruleset on `main` from a checked-in JSON
     (`.github/rulesets/main.json`, applied with `gh api`): no deletion/force push,
     PR required, required checks, linear history. (Done before 2.7 so `main` is
     protected sooner; 2.7 adds the quality gate to the required checks.)
   - [x] 2.9 Docs: `docs/workflow.md`, `CONTRIBUTING.md`, `SECURITY.md` (private
     vulnerability reporting), roadmap → Done, demo.
3. [x] **Runner runs one step locally.** Spawns a command, streams stdout/stderr live,
   reports exit code. *See:* a Python and a shell step print live in the terminal.

   **Steps** (approved 2026-12-04; branch `feat/runner-local-step`, one PR):
   - [x] 3.1 `core` step types: `StepCommand` (program, args, optional working
     dir, extra env), `OutputStream` (stdout/stderr), `OutputLine`, `StepOutcome`
     (exit code or signal). No new deps. *See:* `cargo test -p batchctrl-core`.
   - [x] 3.2 Runner line reader (`output.rs`): pipe → lines, capped at 64 KiB
     (longer lines split, so endless output without a newline can't grow memory),
     lossy UTF-8, final line without newline kept. Unit tests on in-memory input.
   - [x] 3.3 `Executor` trait + `ProcessExecutor`: argv spawn (never a shell),
     stdin null, stdout/stderr lines into a caller's bounded channel, outcome or
     error as the return value, child killed on drop. Dep `thiserror` (`tokio`
     arrived in 3.2). Integration tests with per-OS commands.
   - [x] 3.4 `batchctrl-runner run [--cwd DIR] -- <program> [args…]` prints
     `out |` / `err |` lines live, then the outcome, and exits with the step's
     code; `examples/steps/count.py` and `count.sh`. Dep `anyhow`. Demo.
   - [x] 3.5 CI: `windows-latest` job builds and tests the runner; after merge, add
     it to the ruleset's required checks (`scripts/apply-ruleset.sh`).
   - [x] 3.6 Docs: `architecture.md` (drop _Proposed_ where now decided), roadmap
     → Done, "Start here" → Block 4.

   Ordering between stdout and stderr lines is approximate (separate pipes);
   each stream stays in order.
4. [ ] **Controller ↔ runner link.** Runner registers with the controller (gRPC stream);
   controller dispatches a step; logs stream back. *See:* logs appear live in the
   controller's terminal, from a separate runner process.

   **Steps** (approved 2026-12-05; branch `feat/controller-runner-link`, one PR):
   - [x] 4.1 Step environment (deferred from Block 3): `ProcessExecutor` starts
     every step from a cleared environment plus a fixed per-OS allowlist plus the
     step's declared env; also applies to `run`. Unix (Linux, macOS, BSDs):
     `PATH HOME USER LOGNAME LANG LC_ALL LC_CTYPE TZ TMPDIR`. Windows: `PATH
     PATHEXT SystemRoot SystemDrive windir COMSPEC TEMP TMP USERPROFILE HOMEDRIVE
     HOMEPATH APPDATA LOCALAPPDATA ProgramData ProgramFiles NUMBER_OF_PROCESSORS
     PROCESSOR_ARCHITECTURE`.
     Per-OS tests. *See:* `run -- env` shows only allowlisted variables.
   - [x] 4.2 `tracing` + `tracing-subscriber` (`RUST_LOG` filter) for runner and
     controller lifecycle events (evaluation deferred from Block 3: adopted).
   - [x] 4.3 Protocol: `proto/batchctrl/runner/v1/runner.proto` (bidirectional
     `Session` stream: runner → `Hello`, `OutputLine`, `StepFinished`; controller
     → `Welcome`, `DispatchStep`), codegen in `core` (`tonic-prost-build` +
     `protox`, no system `protoc`), conversions to/from the `core` step types.
     Unit tests.
   - [x] 4.4 Controller `serve [--listen ADDR]` (default `127.0.0.1:7420`; refuses a
     non-loopback address while there is no TLS) with a bearer-token check
     (constant-time, token from env var or file, never a CLI argument), 1 MiB
     message cap; runner `connect --controller URL` sends `Hello` and stays
     connected. *See:* registration logged in two terminals; a wrong token is
     rejected. Three commits:
     - [x] 4.4a `core::secret`: `Secret` (prints `[redacted]`, value only via
       `expose()`) and token loading (`--token-file` or `BATCHCTRL_RUNNER_TOKEN`,
       not both; trailing newline trimmed; empty rejected).
     - [x] 4.4b Controller library + `serve`: loopback-only IP listen address,
       auth interceptor (`subtle`), `Session` handler (`Hello` first within 10 s;
       `runner_name` 1–64 chars, no control characters; replies `Welcome`; logs
       register/disconnect), token at least 32 characters. `Hello`/`Welcome`
       labels validated in `core::protocol::handshake`; Ctrl-C stops `serve`.
     - [x] 4.4c Runner identity (decision 2026-12-08), two commits:
       - [x] Protocol: `Welcome` carries a controller-assigned `runner_id`
         (UUID v7, new per connection); runner names up to 255 characters;
         the controller logs `runner_id` with the name.
       - [x] Runner `connect --controller URL [--name NAME] [--token-file PATH]`:
         loopback-only `http://` URL, `authorization` header marked sensitive,
         `Hello` → `Welcome` (logs the assigned ID), stays connected until the
         stream ends (exit 1, "lost connection") or Ctrl-C (exit 0); a rejected
         token is a clear error. Name defaults to the hostname. Tests use the
         controller library in-process (dev-dependency).
   - [ ] 4.5 Dispatch: `serve --dispatch -- <program> [args…]` (temporary demo
     trigger until the API in Block 7) sends the step to the first runner; the
     runner runs it through its `Executor` and streams lines + outcome back; the
     controller prints them with control characters escaped (runner output is
     untrusted). On disconnect the runner kills its step and exits. Integration
     test with both sides in one process. *See:* the Block 4 demo.
     Localization (decision 2026-12-07): `StepFinished`'s free-text `error`
     becomes structured (shape: decision 2026-12-09). Three commits:
     - [x] 4.5a Protocol + core types: `StepError { kind, detail, stream }`
       replaces `string error = 4` in place; `StepErrorKind` (start failed,
       output failed, wait failed, unknown exit status; `core` adds `Other`);
       controller → runner `UnrecognizedValue { attempt_id, field, value }`.
       Conversions; the runner maps `ExecutorError` → `StepError` (detail
       capped at 4 KiB). Unit tests.
     - [ ] 4.5b Runner: receive loop replaces `Session::closed()`; on
       `DispatchStep` run via the `Executor`, stream `OutputLine`s then
       `StepFinished`; on `UnrecognizedValue` log a warning. One step at a
       time (a second `DispatchStep` while busy: log an error, disconnect). On
       a lost connection kill the step and exit 1. HTTP/2 keepalive both sides.
     - [ ] 4.5c Controller: `serve --dispatch -- <program> [args…]` dispatches
       to the first runner that registers; prints lines and outcome with
       control characters escaped; keeps serving. Unknown or unspecified error
       kind → `Other`, sends `UnrecognizedValue` (best effort), logs a warning
       with both versions. Integration test with both sides in one process.
   - [ ] 4.6 Docs: `architecture.md` "Runner protocol", roadmap → Done, "Start
     here" → Block 5, demo.

5. [ ] **Job definitions.** Load a YAML job of 2+ steps in different languages and run it
   end to end. Definitions load through a definition-source trait (file backend only
   for now). *See:* steps run in order, each log-streamed.
6. [ ] **Durable state.** Postgres: runs / step runs / attempts, each transition persisted
   before it takes effect, with the acting actor recorded. Each run snapshots its
   resolved definition (version + params + overrides). Organization scope on every
   row and team ownership of definitions (single default org/team for now). *See:* kill the controller mid-run, restart,
   state is intact.

   **Deferred to here** (from Block 4): runner reconnect with backoff after a
   lost connection (Block 4's runner kills its step and exits).

7. [ ] **HTTP API + CLI.** Operation catalog exposed as an HTTP API (OpenAPI spec), API
   tokens with scopes, `batchctrl` CLI as a pure API client (`--json`). *See:* start a
   job and tail its logs from the CLI, and via `curl`.

   **Deferred to here** (from Block 4): unauthenticated requests get a uniform,
   empty `404` on every path; no `Server` header or version anywhere; error
   bodies give no service hints; rate limiting. The API listens on its own port,
   separate from the runner listener.

   **Localization** (decision 2026-12-07): every API error carries a stable
   machine `code` (e.g. `run.not_found`), its parameters, and a default English
   `message`, so clients can show it in any language without parsing English.
   Timestamps go out as ISO-8601 UTC and numbers as plain values; clients
   format them. The CLI shows errors from the code and parameters.

8. [ ] **MCP server.** `/mcp` (streamable HTTP, `rmcp`) with tools generated from the
   operation catalog; `batchctrl mcp` stdio bridge. *See:* Claude Code starts a job
   and reads its logs through MCP.
9. [ ] **Live view.** Realtime stream (`LISTEN/NOTIFY` → SSE/WebSocket); minimal React
   page. *See:* a run updating in the browser.

   **Localization** (decision 2026-12-07): an i18n framework from the first
   component: every UI string goes through a message catalog (English only at
   first), dates and numbers through `Intl`. Choose the library when the block
   starts.

10. [ ] **Outbound webhooks.** Subscriptions to controller events; signed (HMAC +
   timestamp), retried with backoff, delivered from a durable outbox, delivery log
   visible via API/CLI/MCP. *See:* a run's events arrive at a local test receiver.
11. [ ] **Pause / resume / cancel** — through API, CLI, and MCP at once.

    **Deferred to here** (from Block 3): cancelling a running step through the
    `Executor` (Block 3 only kills the child when the runner drops it; stopping a
    whole process tree on Windows stays with Block 16).
    - [ ] A step that leaves a background process holding its stdout/stderr open
      (`sh -c 'daemon &'`) keeps the runner waiting after the step exits. Handle
      the step's process tree (process group on Unix; Job Objects on Windows, with
      Block 16) so the runner stops waiting, or kills leftovers, when the step ends.
12. [ ] **Rerun:** whole run, from a step, single step (new attempts, history kept).
13. [ ] **Organizations, teams, users.** User accounts, org and team membership,
    team-owned job definitions and (later) agent configs, permissions/scopes granted
    per team; tokens belong to a user or a team service account. *See:* two teams in
    one org, each seeing and controlling only its own jobs.

    **Deferred to here** (from Block 4): per-runner registration tokens stored in
    the database (scoped, revocable) instead of Block 4's one shared token.
    Persistent runners (decision 2026-12-08): a runner registers once and keeps
    its `runner_id` across reconnects, bound to its own credential; a runner
    may instead register as one-time (retired on disconnect, e.g. one job per
    container), which is Block 4's behavior for every runner.
    - [ ] **Open question:** per-runner credential as a keypair or a plain
      token? Recommended: keypair via mTLS. A one-time registration token
      bootstraps it; the runner generates an Ed25519 key locally and sends
      only a certificate request; the controller (as a small CA) signs a
      short-lived client certificate, renewed automatically. The private key
      never leaves the runner and the database holds no usable secret. Needs
      TLS first, so this would move TLS (Block 15) before this block. Decide
      when the block starts.

    **Localization** (decision 2026-12-07): a locale preference per user,
    falling back to the browser's `Accept-Language`.

14. [ ] **Executor abstraction + containers.** Runner `Executor` trait (process
    executor exists since Block 3); per-step containers via Docker, then Kubernetes Jobs; custom step images.
15. [ ] **Runner packaging.** RPM/DEB (`cargo-deb`, `cargo-generate-rpm`, systemd unit),
    static musl container image.

    **Deferred to here** (from Block 4): TLS (rustls) on the controller ↔ runner
    gRPC link, then allow non-loopback listen addresses. Required before any
    multi-host use: the runner token and dispatched commands must not cross a
    network in plaintext.

    **Deferred to here** (from Block 4): the runner listener stays silent until
    a pre-TLS "knock" preamble authenticates (decision 2026-12-07): the
    controller accepts TCP, sends nothing, reads a fixed-size preamble within a
    few seconds, compares it in constant time, and closes without a byte if it is
    wrong or late (logging the rejection locally); only then does TLS + gRPC
    start. Because it crosses the network before TLS, the preamble is replay-
    resistant (timestamp + nonce + HMAC under a key separate from the bearer
    token; stale timestamps and seen nonces rejected). The runner writes it via a
    custom connector. HTTP/2 keepalive to detect dead runners lands in 4.5.

16. [ ] **Windows runner.** Windows process executor (Job Objects for cancel, pause
    semantics without suspend), PowerShell/`.exe` steps, Windows Service, MSI/winget
    packaging. *See:* a job running steps on a Windows runner, cancelled cleanly.

## Phase 2: AI agent
- [ ] **Agent core** (`agent` crate): optional, disabled unless enabled *and* a provider
  key is configured; Anthropic and/or OpenAI; event-driven; acts only via the operation
  catalog under its own scoped token; optional human approval for destructive
  operations. Runner-side agent: not planned for now.
- [ ] **Skills + lifecycles:** agent config in one file, skills as markdown files in a
  directory alongside it. Config decides at which lifecycle points the agent runs
  (pre-run, step failed, run finished, on demand, …) and with which skills,
  tools/scopes, provider, and approval policy.
- [ ] **Usage, cost, budgets:** per-call token usage, computed cost (versioned price
  table), rollups, budgets enforced before each call.
- [ ] **Session records:** full agent sessions stored for audit/review, secrets
  redacted, separate read scope, retention policy, per-config opt-out.
- [ ] **Pre-run gate:** agent approves/rejects a run before it is queued; may propose
  run-level overrides within owner-allowed fields.
- [ ] **Webhook interception:** agent may hold, suppress, or enrich a webhook payload
  before delivery (never change its destination).
- [ ] **Config/skill sources:** database and HTTP sources (pinned) besides files; same
  mechanism for job definitions.
- [ ] Generated API clients for major languages (from the OpenAPI spec)
- [ ] DAG step dependencies

## Phase 3: cloud-native executors
- [ ] **Research first** (iterative research): cloud batch services (e.g. AWS Batch,
  Google Cloud Batch, Azure Batch) and raw compute (provision VM, run, tear down)
  across providers; log retrieval, cancellation, cost, credentials model. Not tied to
  one provider.
- [ ] Implement executors behind the runner `Executor` trait, starting with the
  provider the research favors.

## Later (backlog)
- [ ] Scheduling (cron/triggers)
- [ ] Retries and timeouts per step
- [ ] Full web UI / dashboard
- [ ] Notifications (may be built on webhooks)
- [ ] Inbound webhooks to trigger runs (signed)
- [ ] Helm chart; package repos (COPR, PPA/packagecloud); later distro submission
- [ ] Evaluate `actionlint` for the GitHub workflows (deferred in Block 2). Trigger:
  when there are more workflows than `ci.yml` and `commits.yml`.
- [ ] **Localization** (decision 2026-12-07): translations of the UI and the
  API's default messages, localized CLI messages and `--help` (evaluate Fluent),
  locale negotiation, translator workflow and contributor docs. Trigger: the UI
  is stable, or a contributor offers a translation.
- [ ] Fork PRs get no SonarQube analysis (no OIDC token), so they can't pass the
  required gate (Block 2). Trigger: before the first outside contribution.

## Notes / decisions
- 2026-10-12 — **Topology:** runners talk only to the controller; the controller is the
  single writer to the database. React frontend for the UI.
- 2026-10-12 — **One backend:** the controller serves the HTTP API and the realtime
  event stream (WebSocket/SSE) directly; no separate Node backend/BFF for now.
- 2026-10-12 — **Realtime:** start with Postgres `LISTEN/NOTIFY` fanned out over
  WebSocket; add NATS/Redis only if outgrown.
- 2026-12-03 — **Language: all Rust** for controller and runner. Considered a Rust runner
  + TypeScript controller split; rejected because the controller holds the state machine
  (where Rust's exhaustive matching pays off most), a split duplicates domain/protocol
  types across two toolchains, and a single-binary controller is easier to self-host.
- 2026-12-03 — **Workspace:** one Cargo workspace: `core` (shared domain + protocol
  types), `controller`, `runner`, `cli` (phase 2 adds `agent`). Frontend types generated from Rust (`ts-rs` or
  OpenAPI via `utoipa`, choose when Block 7/9 starts).
- 2026-12-03 — **Runner distribution:** RPM/DEB packages (aim: open source, eventually
  package repos) and container images (Docker/Kubernetes).
- 2026-12-03 — **Step execution modes: support all three** (see `docs/architecture.md`
  → Execution model): process mode on the runner host/image, per-step containers
  (Docker or Kubernetes Jobs), and custom images (per-step images and custom runner
  images built on the base runner image).
- 2026-12-03 — **Definitions: YAML.** Steps linear first; the format must be able to
  express a DAG later (e.g. optional `needs:` per step) without breaking changes.
- 2026-12-03 — **Persistence: Postgres** (confirmed).
- 2026-12-03 — **API-first, AI-ready.** Every capability is an operation in a single
  controller operation catalog; the HTTP API, CLI, MCP server, UI, and (phase 2) AI agent
  are all clients of it. Nothing bypasses it to reach the DB or runners. Agents can use
  MCP, the CLI (`--json`), `curl`, or generated clients.
- 2026-12-03 — **MCP in phase 1:** served by the controller at `/mcp` (streamable HTTP,
  official Rust SDK `rmcp`), plus a `batchctrl mcp` stdio bridge. Tools are generated
  from the operation catalog.
- 2026-12-03 — **AI agent in phase 2**, structure in phase 1: actor recorded on every
  state transition; scoped API tokens; operation catalog reusable as agent tools.
  Providers via raw HTTP (`reqwest`) behind a provider trait — no official Anthropic or
  OpenAI Rust SDKs exist. Off by default (needs explicit enable + API key).
- 2026-12-03 — **Agent skills + lifecycles (phase 2):** agent config file + a directory
  of markdown skills. Config binds lifecycle events to agent invocations. Phase-1
  implication: controller events are a typed enum in `core` (the same events feed the
  realtime stream, audit, and later agent triggers). Details open (see architecture).
- 2026-12-03 — **Security in everything** (core principle in `CLAUDE.md`): untrusted
  agent inputs, least privilege, secret redaction, human approval for code-executing
  changes.
- 2026-12-03 — **Pre-run gate (phase 2):** agent can approve/reject a run before it is
  queued. Proposed states `gating` and terminal `rejected`; decision persisted with
  reasoning; timeout + failure policy per config (default: fail closed); human
  override recorded.
- 2026-12-03 — **Agent config changes:** never edit a definition in place; agent
  produces a run-level override or new definition version, diff stored with the run.
  Owners allowlist modifiable fields; command/image changes always need human approval.
- 2026-12-03 — **Config, skill, and definition sources:** one source trait, backends:
  file (phase 1), database and HTTP (later; remote sources explicitly configured and
  pinned). Record version/hash used per run and per agent invocation.
- 2026-12-03 — **AI usage and cost:** store raw token usage per LLM call (source of
  truth) plus computed cost and price-table version; rollups; budgets enforced before
  each call (also caps runaway/injected loops).
- 2026-12-03 — **Agent sessions:** stored in full by default (prompts, skill versions,
  messages, tool calls/results, decision, provider reasoning summaries) with secret
  redaction, a separate read scope, retention → metadata-only, per-config opt-out.
  Postgres `jsonb` first; object storage if it grows.
- 2026-12-03 — **Webhooks (phase 1, outbound):** both SSE/WebSocket and webhooks.
  Signed, retried, durable outbox, delivery log; SSRF protections configurable.
  Phase 2: agent may hold/suppress/enrich payloads, never change destinations
  (exfiltration risk); destinations come from configuration only.
- 2026-12-03 — **Organizations and teams in open source.** Organization scope on every
  row from the first schema; teams within an org own definitions (and later agent
  configs); permissions are granted per team; tokens belong to a user or a team
  service account. A basic install has one default org and team.
- 2026-12-03 — **Cloud-native executors (phase 3):** runner-side `Executor` backends for
  cloud batch services and raw compute, multi-provider; research before choosing.
  The runner runs inside the user's cloud and calls its APIs there, so cloud
  credentials never leave the user's account and runners still talk only to the
  controller.
- 2026-12-03 — **License: Apache-2.0.**
- 2026-12-03 — **Public repo, CI on GitHub Actions.** Everything in the repo and its
  history is public from then on.
- 2026-12-03 — **AI-assistance disclosure** in `README.md`: built with Claude Code, a
  human maintainer owns design and reviews every change; AI-assisted commits carry a
  `Co-Authored-By` trailer.
- 2026-12-03 — **Roadmap stays in the repo** (`docs/roadmap.md`) as the source of truth
  for plan and decisions; it is versioned with the code and read at the start of every
  session. Once the repo is public, individual work items may also become GitHub
  Issues linked from here.
- 2026-12-03 — **One repo (monorepo):** Cargo workspace, React UI (`web/`), packaging,
  docs, and later the Helm chart live together, so protocol/API changes and both sides
  of them land in one commit and one CI run. Generated language clients may get their
  own repos later if their ecosystems require it.
- 2026-12-04 — **One repo** confirmed; **DCO sign-off** required on every commit
  (`git commit -s`), checked in CI against the author email. No CLA.
- 2026-12-04 — **Commit format: Conventional Commits** with crate/area scopes, header
  ≤ 72 chars. One linter (`scripts/commit-msg-lint.sh`) used by the git hook
  (`.githooks/`), the `commit` skill, and CI. GitHub rulesets can't enforce message
  format on a personal-account repo (Enterprise-org feature), so a required CI
  status check enforces it.
- 2026-12-04 — **GitHub rulesets** (not classic branch protection) on `main`: no
  deletion/force push, PR required, required status checks, linear history; **rebase
  merging only** so each validated, signed-off commit lands intact.
- 2026-12-04 — **SonarQube Cloud** as soon as the repo is public (Block 2). Rust is
  supported: `cargo sonar-scanner`, Clippy JSON import, LCOV coverage.
- 2026-12-04 — **Coding standards** (`docs/coding-standards.md`): rustdoc on every
  public item (lint-enforced), small single-purpose files, reuse/extract on second
  use, typed errors and no panics, security rules, tests with coverage.
- 2026-12-04 — **Claude Code setup:** skills `feature-development`, `commit` (the only
  way to commit; a PreToolUse hook blocks raw `git commit` and `--no-verify`),
  `handoff`; hooks: session-start orientation, rustfmt after edits; path-scoped rules
  for Rust and GitHub workflows.
- 2026-12-04 — **Sessions:** one segment of work per session; hand off before
  switching topics or well before ~400k tokens. Handoffs in `temp/handoffs/`
  (git-ignored; only `temp/README.md` is tracked).
- 2026-12-04 — **Dev platforms:** macOS, Linux, Windows (Git Bash or WSL2). Tooling is
  bash 3.2+ and `jq`; `.gitattributes` forces LF; CI tests tooling on all three.
  Fallback if bash becomes a burden: a Rust `cargo xtask`.
- 2026-12-04 — **Windows runners: yes**, shipped after Linux packaging (Block 16).
  OS-specific process handling behind the `Executor` trait; CI builds the runner for
  Windows from Block 3 on so it stays portable. Details in `docs/architecture.md`.
- 2026-12-04 — **Crate names:** directories `crates/{core,controller,runner,cli}`,
  packages prefixed `batchctrl-` (a crate named `core` would shadow Rust's built-in
  `core` library). Binaries: `batchctrl-controller`, `batchctrl-runner`, and
  `batchctrl` (the CLI).
- 2026-12-04 — **Toolchain:** Rust installed via the official `rustup` script;
  stable pinned in `rust-toolchain.toml`; edition 2024; `rust-version` (MSRV) equals
  the pinned toolchain.
- 2026-12-04 — **CLI parsing: `clap`** (derive feature) for all three binaries.
  Considered `argh` (smaller, fewer features) and hand-rolled parsing.
- 2026-12-04 — **Tool versions in one file:** `scripts/tool-versions.env`, read by
  `check.sh` and CI; docs point to it instead of repeating versions.
- 2026-12-04 — **shellcheck** lints every repo shell script, in `check.sh` and CI.
- 2026-12-04 — **Dependabot and the DCO:** PRs opened by `dependabot[bot]` skip
  only the sign-off rule (bots can't certify the DCO); headers are still linted.
  Judged by the PR author, which commits can't spoof. Merge commits are rejected.
- 2026-12-04 — **Dependabot:** `cargo`, `github-actions` (SHA pins + version
  comments), and `rust-toolchain`; weekly; one group per ecosystem; default
  cooldown. `check.sh` fails when `rust-version` ≠ the toolchain's major.minor, so
  a toolchain bump PR needs the MSRV bump added before it can merge.
- 2026-12-04 — **Repo public** at github.com/NebraskaCoder/batchctrl. Settings:
  rebase merge only, auto-delete merged branches, wiki off, secret scanning + push
  protection, Dependabot alerts + security updates, private vulnerability
  reporting.
- 2026-12-04 — **Ruleset as code:** `.github/rulesets/main.json` +
  `scripts/apply-ruleset.sh`. Required checks pinned to the GitHub Actions app
  (`integration_id` 15368); branches need not be up to date before merging; no
  bypass actors.
- 2026-12-04 — **SonarQube Cloud: secretless analysis** (GitHub OIDC → 30-minute
  project token; no stored `SONAR_TOKEN`). Analysis runs in a job that executes no
  repo code; build, tests, and reports run in a separate job without
  `id-token: write`. Automatic Analysis off. Quality gate required in the ruleset.
  Known gap: fork PRs get no OIDC token, so no analysis and no gate; revisit when
  outside contributions start.
- 2026-12-04 — **Signed history:** every commit on `main` carries the maintainer's
  GPG signature (history re-signed with a force push while the repo had no forks
  or clones; trees unchanged). The maintainer's PRs land by fast-forwarding `main`
  to the signed PR head: GitHub accepts it under the ruleset when the commit is an
  open PR's head with all required checks passing, and marks the PR merged.
  GitHub's "Rebase and merge" re-creates commits unsigned, so it is not used for
  them. Not a requirement for other contributors.
- 2026-12-04 — **Security policy:** `SECURITY.md`; vulnerabilities reported
  through GitHub private vulnerability reporting (no public issues, no email).
- 2026-12-04 — **CI installs tools with `taiki-e/install-action`** (SHA-pinned,
  checksum-verified prebuilt binaries, `fallback: none` so the job token never
  reaches cargo-binstall). Maintainer is a rust-lang org member; the action is used
  in rust-lang and tokio-rs CI. Considered building/downloading ourselves (slower,
  more script to maintain).
- 2026-12-03 — **Pace:** slow, reviewable increments; the user reviews code and may
  pivot decisions. Each building block must end in something visibly running.
- 2026-12-04 — **Merging the maintainer's PRs:** fast-forward `main` to the signed
  PR head with `scripts/merge-pr.sh` (checks green, every commit `%G? == G`,
  confirmation prompt), not GitHub's "Rebase and merge", which re-creates commits
  unsigned. Contributors' fork PRs still use "Rebase and merge". The signature
  check accepts any key git trusts rather than pinning the maintainer's key.
- 2026-12-04 — **Block 3 dependencies:** `tokio` (only the `process`, `io-util`,
  `rt-multi-thread`, `macros`, `sync` features), `thiserror` (library errors),
  `anyhow` (binary mains). `tracing` held off to Block 4.
- 2026-12-04 — **Step environment:** inherited from the runner in Block 3 (run locally
  by the user); cleared + allowlist once the runner holds credentials (Block 4).
- 2026-12-04 — **Deferrals:** anything held off is written into this roadmap under
  the block that picks it up or evaluates it (or the backlog, with a trigger).
- 2026-12-05 — **Runner protocol: gRPC with `tonic` + `prost`** (0.14), one
  bidirectional `Session` stream dialed out by the runner (runners never accept
  connections). Protobuf compiled by `protox` (pure Rust) so no `protoc` install
  is needed on dev machines or CI. Generated code lives in `core`.
- 2026-12-05 — **Runner auth (Block 4):** one shared bearer token from an env var
  or file (never a CLI argument), compared in constant time (`subtle`); controller
  listens on loopback only until TLS (Block 15); per-runner DB tokens in Block 13.
- 2026-12-05 — **Step environment:** cleared + fixed per-OS allowlist + the step's
  env, for dispatched steps and local `run` alike; configurable with job
  definitions (Block 5).
- 2026-12-05 — **Logging: `tracing` + `tracing-subscriber`** for lifecycle events
  (`RUST_LOG`); step output stays plain printed lines.
- 2026-12-07 — **Coverage: at least 95% line coverage** of the workspace,
  enforced by `scripts/check.sh` (`cargo llvm-cov --fail-under-lines`), so locally
  and in CI. Binaries are tested end to end. `llvm-tools-preview` is a pinned
  toolchain component. SonarQube's gate on new code is the second check, raised
  from 80% to 95% the same day. 95% is the floor; aim as high as is practical.
- 2026-12-07 — **Block 4.4 details:** our own small `core::secret::Secret` type (not
  `secrecy`); controller default listen `127.0.0.1:7420`; token from
  `--token-file` or `BATCHCTRL_RUNNER_TOKEN` (not both), at least 32 characters;
  the runner also refuses a non-loopback controller URL until TLS; new dependency
  `tokio-stream` (channel → gRPC response stream); `tokio` features `time`
  (the `Hello` timeout) and `signal` (Ctrl-C).
- 2026-12-07 — **Silent runner listener:** the controller's runner port never
  reveals what it is to an unauthenticated peer: a pre-TLS knock preamble
  (Block 15) gates the connection, and failure closes it silently. The HTTP API
  can't be silent, so it does the next best thing (uniform `404`, no
  fingerprints; Block 7).
- 2026-12-07 — **Localization:** designed for early, translated late. Operator-
  and machine-facing text stays English and is never localized: logs, the runner
  protocol, job definition keys, audit records. Code never branches on
  human-readable text; anything a user may see in another language travels as a
  stable code plus parameters (runner step errors from 4.5, API errors from
  Block 7) and is phrased by the client. The UI uses a message catalog from its
  first component (Block 9); users get a locale preference (Block 13);
  translations and localized CLI text come later (backlog).
- 2026-12-08 — **Runner identity:** the controller assigns every runner
  connection a fresh, unique `runner_id` (UUID v7: random, so unguessable, and
  time-ordered, which suits Postgres indexes), sent in `Welcome`. The ID is
  the identity; the runner's name is a display label that need not be unique,
  up to 255 characters (fits any fully qualified hostname), no control
  characters, defaulting to the machine's hostname (fallback `runner` if the
  hostname isn't a valid label). Every connection is one-time for now: on
  disconnect its ID is retired (kept for audit from Block 6, never reused).
  The controller never accepts an ID back from a runner, because with one
  shared token any runner could claim another's identity; persistent runners
  wait for per-runner credentials (Block 13). New dependencies: `uuid` (`v7`)
  in the controller, `gethostname` in the runner.
- 2026-12-09 — **Structured step errors:** `StepFinished` reports a runner-side
  failure as `StepError { kind, detail, stream }`: `kind` is a stable enum the
  UI phrases in any language (start failed, output failed, wait failed, unknown
  exit status); `detail` is the OS's text, shown as is, untrusted, capped at
  4 KiB; `stream` is set only for output failures. Replaces `string error = 4`
  in place (v1 was unreleased). A kind the controller doesn't recognize (or
  `UNSPECIFIED`) is kept as `Other` with its detail, never dropped; the
  controller logs a warning with both versions and, if the connection is still
  open, sends the runner `UnrecognizedValue { attempt_id, field, value }` so it
  can warn that its version and the controller's likely differ. The notice is
  generic, for reuse as other enums grow.
