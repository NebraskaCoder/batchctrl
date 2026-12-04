# batchctrl

A batch job orchestrator: runs jobs made of steps written in multiple languages, with full
visibility (status, logs, history) and control (pause, resume, cancel, rerun a job or
individual steps). Early stage. Work in small, incremental changes.

## Status
Greenfield: no code, stack, or tooling chosen yet. Before making architectural or stack
choices, confirm with the user, then record the decision in `docs/roadmap.md` under
"Notes / decisions" and update this file.

## Build & test
_TBD once the stack is chosen._ Add the real build, test, and lint commands here, plus
the one check that must pass after every change.

## Layout
_TBD._ Only `docs/` exists so far.

## Core principles
- Language-agnostic execution: steps run as external processes/runtimes, never assume
  one language. The orchestrator talks to steps through a defined contract, not by
  embedding language runtimes.
- State is durable and authoritative: every job/step state transition is persisted
  before it takes effect, so pause/resume/rerun survive orchestrator restarts.
- Reruns create new attempts; they never overwrite history.
- Domain terms (job, step, run, attempt) and state machine → `docs/architecture.md`.
  Use those terms consistently in code and docs.

## Start here each session
Read `docs/roadmap.md`; its "Start here" section names the next task. Keep it current:
at the end of a session, move shipped items to Done and record decisions.

## Docs (read on demand)
- Roadmap, status, decisions → `docs/roadmap.md`
- Domain model, states, control semantics → `docs/architecture.md`
