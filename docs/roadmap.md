# Roadmap & status

> Living document. At the end of each session, update: move shipped items to Done,
> note decisions, adjust next steps.

## ▶ Start here (next session)
**Task: Block 1 (workspace + tooling).** All phase-1 design questions are settled (see
Notes / decisions). After Block 1, fill in Build & test and Layout in `CLAUDE.md`.

## Done
- [x] Project memory scaffolded (`CLAUDE.md`, `docs/`) — 2026-10-11
- [x] Stack and phase-1 design decided (Rust, YAML, Postgres, API-first) — 2026-12-03

## Phase 1: building blocks (one at a time, each ends in something visible)
Each block is small enough to review in one sitting and ends with a demo you can run
and watch. Order may change as decisions pivot.

1. [ ] **Workspace + tooling.** Cargo workspace (`core`, `controller`, `runner`, `cli`),
   fmt/clippy/test passing, CI. *See:* `cargo run -p runner -- --help`.
2. [ ] **Runner runs one step locally.** Spawns a command, streams stdout/stderr live,
   reports exit code. *See:* a Python and a shell step print live in the terminal.
3. [ ] **Controller ↔ runner link.** Runner registers with the controller (gRPC stream);
   controller dispatches a step; logs stream back. *See:* logs appear live in the
   controller's terminal, from a separate runner process.
4. [ ] **Job definitions.** Load a YAML job of 2+ steps in different languages and run it
   end to end. *See:* steps run in order, each log-streamed.
5. [ ] **Durable state.** Postgres: runs / step runs / attempts, each transition persisted
   before it takes effect, with the acting actor recorded. *See:* kill the controller
   mid-run, restart, state is intact.
6. [ ] **HTTP API + CLI.** Operation catalog exposed as an HTTP API (OpenAPI spec), API
   tokens with scopes, `batchctrl` CLI as a pure API client (`--json`). *See:* start a
   job and tail its logs from the CLI, and via `curl`.
7. [ ] **MCP server.** `/mcp` (streamable HTTP, `rmcp`) with tools generated from the
   operation catalog; `batchctrl mcp` stdio bridge. *See:* Claude Code starts a job
   and reads its logs through MCP.
8. [ ] **Live view.** Realtime stream (`LISTEN/NOTIFY` → WebSocket); minimal React page.
   *See:* a run updating in the browser.
9. [ ] **Pause / resume / cancel** — through API, CLI, and MCP at once.
10. [ ] **Rerun:** whole run, from a step, single step (new attempts, history kept).
11. [ ] **Container execution.** Per-step containers via Docker, then Kubernetes Jobs;
    custom step images.
12. [ ] **Runner packaging.** RPM/DEB (`cargo-deb`, `cargo-generate-rpm`, systemd unit),
    static musl container image.

## Phase 2
- [ ] **AI agent integration** (`agent` crate): optional, disabled unless enabled *and* an
  API key is configured; Anthropic and/or OpenAI; event-driven; acts only via the
  operation catalog under its own scoped token; optional human approval for
  destructive operations. Runner-side agent: not planned for now.
- [ ] **Agent skills + lifecycles:** agent config in one file, skills as markdown files
  in a directory alongside it; the agent consumes skills. Config decides at which
  lifecycle points the agent is invoked (e.g. run failed, step failed, run finished,
  on demand) and with which skills, tools/scopes, provider, and approval policy.
- [ ] Generated API clients for major languages (from the OpenAPI spec)
- [ ] DAG step dependencies

## Later (backlog)
- [ ] Scheduling (cron/triggers)
- [ ] Retries and timeouts per step
- [ ] Full web UI / dashboard
- [ ] Notifications
- [ ] Helm chart; package repos (COPR, PPA/packagecloud); later distro submission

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
  OpenAPI via `utoipa`, choose when Block 6/8 starts).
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
- 2026-12-03 — **Pace:** slow, reviewable increments; the user reviews code and may
  pivot decisions. Each building block must end in something visibly running.
