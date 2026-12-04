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

## Control surfaces (decided 2026-12-03)
- **Operation catalog:** the controller defines each capability once (start run, status,
  logs, pause, resume, cancel, rerun, …) with typed input/output and a required scope.
- **Clients of the catalog:** HTTP API (OpenAPI), `batchctrl` CLI (API client only,
  `--json` output), MCP server (`/mcp` + stdio bridge), React UI, and the phase-2 agent.
  No client reaches the DB or runners directly.
- **Actors:** every state transition records who caused it (user, API token, MCP client,
  agent, system). Tokens carry scopes, so an agent can be limited (e.g. read + rerun).
- **AI agent (phase 2):** optional, off unless enabled and a provider key is set.
  Providers (Anthropic, OpenAI, or both) sit behind a provider trait; the agent reacts
  to controller events and uses catalog operations as its tools, with optional human
  approval for destructive operations.
- **Agent skills + lifecycles (phase 2, proposed shape):** an agent config file plus a
  directory of markdown skills (frontmatter: name, description; body: instructions).
  The agent sees skill names/descriptions up front and loads a skill's full body only
  when relevant. The config maps lifecycle events (e.g. `run.failed`, `step.failed`,
  `run.succeeded`, on-demand via API/MCP) to invocations: which skills, which catalog
  operations/scopes, which provider/model, and the approval policy.
- **Events:** controller events are one typed enum in `core`. They drive the realtime
  stream, the audit trail, and (phase 2) agent lifecycle triggers.

## Open questions
- _None blocking phase 1._ Later: DAG semantics; runner-side agent.
- Agent skills: global only, or can a job definition bundle/reference its own skills?
  Config file format (YAML for consistency with job definitions?).

Settled: all Rust (controller + runner); runners ↔ controller only; controller is sole
DB writer and serves the API + realtime stream; step execution modes and control
surfaces above; YAML definitions (linear first, DAG-ready); Postgres. See `docs/roadmap.md` → Notes / decisions.
