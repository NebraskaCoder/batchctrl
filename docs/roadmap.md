# Roadmap & status

> Living document. At the end of each session, update: move shipped items to Done,
> note decisions, adjust next steps.

## ▶ Start here (next session)
**Task: settle the remaining open questions, then start Block 1.** Remaining questions
in `docs/architecture.md`: job definition format, linear vs. DAG, persistence (confirm
Postgres). Record each answer under Notes / decisions. Then do Block 1 (workspace +
tooling) and fill in Build & test and Layout in `CLAUDE.md`.

## Done
- [x] Project memory scaffolded (`CLAUDE.md`, `docs/`) — 2026-10-11
- [x] Stack decided: all Rust, Cargo workspace — 2026-12-03

## Next: building blocks (one at a time, each ends in something visible)
Each block is small enough to review in one sitting and ends with a demo you can run
and watch. Order may change as decisions pivot.

1. [ ] **Workspace + tooling.** Cargo workspace (`core`, `controller`, `runner`), fmt/
   clippy/test passing, CI. *See:* `cargo run -p runner -- --help`.
2. [ ] **Runner runs one step locally.** Runner spawns a command, streams stdout/stderr
   live, reports exit code. *See:* a Python and a shell step print live in the terminal.
3. [ ] **Controller ↔ runner link.** Runner registers with the controller (gRPC stream);
   controller dispatches a step; logs stream back. *See:* logs appear live in the
   controller's terminal, from a separate runner process.
4. [ ] **Job definitions.** Load a job of 2+ steps in different languages from a file and
   run it end to end. *See:* steps run in order, each log-streamed.
5. [ ] **Durable state.** Persist runs / step runs / attempts in Postgres before each
   transition takes effect; CLI `status` and `logs`. *See:* kill the controller mid-run,
   restart, and the run's state is intact.
6. [ ] **API + live view.** HTTP API + realtime stream (`LISTEN/NOTIFY` → WebSocket);
   minimal React page showing a run live. *See:* a run updating in the browser.
7. [ ] **Pause / resume / cancel.** *See:* pause a live run from CLI/UI, resume it.
8. [ ] **Rerun:** whole run, from a step, single step (new attempts, history kept).
9. [ ] **Container execution.** Per-step containers via Docker, then Kubernetes Jobs;
   custom step images.
10. [ ] **Runner packaging.** RPM/DEB (`cargo-deb`, `cargo-generate-rpm`, systemd unit),
    static musl container image.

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
  types), `controller`, `runner`. Frontend types generated from Rust (`ts-rs` or
  OpenAPI via `utoipa`, choose when Block 6 starts).
- 2026-12-03 — **Runner distribution:** RPM/DEB packages (aim: open source, eventually
  package repos) and container images (Docker/Kubernetes).
- 2026-12-03 — **Step execution modes: support all three** (see `docs/architecture.md`
  → Execution model): process mode on the runner host/image, per-step containers
  (Docker or Kubernetes Jobs), and custom images (per-step images and custom runner
  images built on the base runner image).
- 2026-12-03 — **Pace:** slow, reviewable increments; the user reviews code and may
  pivot decisions. Each building block must end in something visibly running.
