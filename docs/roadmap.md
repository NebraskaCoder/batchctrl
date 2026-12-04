# Roadmap & status

> Living document. At the end of each session, update: move shipped items to Done,
> note decisions, adjust next steps.

## ▶ Start here (next session)
**Task: choose the stack and scope the MVP.** First, the user picks the implementation
language (see the pending note under Notes / decisions). Then work through the remaining
"Open questions" in `docs/architecture.md` with the user. Record each answer under Notes / decisions, then
fill in Build & test and Layout in `CLAUDE.md`.

## Done
- [x] Project memory scaffolded (`CLAUDE.md`, `docs/`) — 2026-10-11

## Next (one at a time)
- [ ] Decide stack, definition format, persistence, first visibility surface
- [ ] Initialize repo and tooling (build/test/lint) with a passing check
- [ ] MVP: define a job of 2+ steps in different languages and run it end to end
- [ ] Persist run/step state; show status and logs
- [ ] Pause / resume / cancel
- [ ] Rerun: whole run, from a step, single step

## Later (backlog)
- [ ] Scheduling (cron/triggers)
- [ ] Retries and timeouts per step
- [ ] Web UI / dashboard
- [ ] Notifications

## Notes / decisions
- 2026-10-12 — **Topology:** runners talk only to the controller; the controller is the
  single writer to the database. React frontend for the UI.
- 2026-10-12 — **One backend:** the controller serves the HTTP API and the realtime
  event stream (WebSocket/SSE) directly; no separate Node backend/BFF for now.
- 2026-10-12 — **Realtime:** start with Postgres `LISTEN/NOTIFY` fanned out over
  WebSocket; add NATS/Redis only if outgrown.
- _Pending:_ implementation language for controller/runner. Ranked shortlist from the
  2026-10-12 discussion: Rust (recommended), Go, TypeScript; Rust runner + TS controller
  split noted as a middle path.
