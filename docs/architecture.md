# Architecture

> Living document. Sections marked _Proposed_ are starting points, not decisions —
> confirm with the user before treating them as settled, then drop the marker.

## Domain terms
- **Job definition** — a versioned description of a job: its steps, their order /
  dependencies, inputs, and per-step runtime (language, command, image, etc.).
- **Step** — one unit of work inside a job definition. Runs in a specific language/runtime.
- **Run** — one execution of a job definition. Has its own state and parameters.
- **Step run** — one step's execution within a run.
- **Attempt** — one try of a step run. Retries and manual reruns add attempts; earlier
  attempts and their logs are kept.

## Job/step states _(Proposed)_
`pending → queued → running → succeeded | failed | cancelled`, plus `paused`.

- **Pause**: no new steps start; in-flight steps either finish (graceful) or are
  suspended if the runtime supports it. Resume continues from the first incomplete step.
- **Cancel**: stops in-flight steps and marks the run terminal.
- **Rerun**: of a whole run (new run, same definition + params), from a given step
  (that step and everything downstream), or of a single step only.

## Execution model _(Proposed)_
- Orchestrator owns scheduling and state; workers/executors run step processes.
- Steps are invoked via a language-neutral contract (e.g. command + env vars + stdin/
  stdout or files for inputs/outputs, exit code for result). Language SDKs, if any, are
  thin helpers over that contract.
- Logs and outputs are captured per attempt.

### Step execution modes (decided 2026-12-03)
The runner supports three ways to execute a step; the step contract must work the same
in all of them.
- **Process mode:** the runner spawns the step as a local process on its host or inside
  its own container. Language runtimes come from the host or a "fat" runner image.
- **Container mode:** the runner launches a separate container per step, via the Docker
  API or as a Kubernetes Job. The step declares its image.
- **Custom images:** steps may name any user-provided image (container mode), and users
  may build custom runner images on top of the base runner image (process mode).

## Open questions
- How job definitions are authored (YAML/JSON, code, UI).
- Persistence store. (Leaning Postgres: realtime plan relies on `LISTEN/NOTIFY`.)
- Step dependency model: linear vs. DAG.
- Visibility surface: CLI, web UI, API — which first? (UI will be React talking to the
  controller's API; question is what ships first.)

Settled: all Rust (controller + runner); runners ↔ controller only; controller is sole
DB writer and serves the API + realtime stream; step execution modes above. See `docs/roadmap.md` → Notes / decisions.
