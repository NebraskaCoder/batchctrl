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
Phase 2 adds `pending → gating → queued | rejected` when a pre-run gate is configured.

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
- Each run snapshots its resolved definition (definition version + params + any
  overrides) at creation; reruns and audits use the snapshot.
- **Executors** (trait decided 2026-12-04, Block 3): the runner executes steps
  through an `Executor` trait (`crates/runner/src/executor.rs`). Backends:
  process, Docker, Kubernetes Jobs (phase 1); cloud batch services and raw cloud
  compute (phase 3, multi-provider). Cloud executors run inside the user's cloud, so
  credentials stay there.
- **Windows runners** (decided 2026-12-04): supported, shipped after Linux packaging.
  Windows differs where the runner is most sensitive: no POSIX signals (cancel uses
  Job Objects to stop a whole process tree), no clean process suspend for pause,
  steps are `.exe`/PowerShell, Windows containers are niche, and packaging is
  MSI/winget plus a Windows Service. So OS-specific process handling lives behind the
  `Executor` trait from the start, and CI builds the runner for Windows from its first
  block so the code stays portable.

### Step execution modes (decided 2026-12-03)
The runner supports three ways to execute a step; the step contract must work the same
in all of them.
- **Process mode:** the runner spawns the step as a local process on its host or inside
  its own container. Language runtimes come from the host or a "fat" runner image.
- **Container mode:** the runner launches a separate container per step, via the Docker
  API or as a Kubernetes Job. The step declares its image.
- **Custom images:** steps may name any user-provided image (container mode), and users
  may build custom runner images on top of the base runner image (process mode).

### Process executor (decided 2026-12-04, Block 3)
How process mode runs a step today (`ProcessExecutor`):
- **Command:** a program plus an argument list (`StepCommand` in `core`), started
  directly, never through a shell; a step that wants a shell names it as the program.
  Optional working directory and extra environment variables.
- **Input:** no stdin, so a step cannot read the runner's terminal.
- **Environment:** starts empty, then gets the runner's variables from a fixed
  per-OS allowlist (`PATH`, home, temp, locale, and on Windows the system
  variables programs need; `crates/runner/src/executor/step_env.rs`), then the
  step's own variables. A step cannot read the runner's credentials.
- **Output:** stdout and stderr are read as lines (no line ending; invalid UTF-8
  replaced; lines over 64 KiB split, so output cannot grow runner memory) and sent
  through a bounded channel as they arrive. Each stream stays in order; ordering
  between the two is approximate.
- **Result:** `StepOutcome`: exited with a code (`0` = success), or killed by a
  signal (Unix). A step that runs and fails is an outcome; failing to start, read,
  or wait for it is an `ExecutorError`.
- **Lifetime:** the child is killed if the runner abandons the run. Cancelling,
  pausing, and process-tree handling (background processes that outlive the step)
  are roadmap Blocks 11 and 16.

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
  stream (SSE/WebSocket), webhooks, the audit trail, and (phase 2) agent triggers.
- **Webhooks:** subscriptions to events, delivered from a durable outbox (event and
  delivery rows written in the same transaction), HMAC-signed with timestamp, retried
  with backoff, delivery log queryable. SSRF protections configurable. Payloads never
  contain secrets.
- **Organizations and teams:** every row carries an organization scope. Teams within an
  org own job definitions (and later agent configs); users belong to teams; scopes are
  granted per team. Tokens belong to a user or a team service account and never cross
  organizations. A basic install has one default org and team.

## Agent governance (phase 2, proposed)
- **Pre-run gate:** agent approves/rejects a run in `gating`. Timeout and failure
  policy per config (default fail closed). Decision + reasoning persisted; humans with
  the right scope can override (recorded).
- **Changes to job config:** run-level overrides or new definition versions only, diff
  stored with the run; owner allowlists modifiable fields; command/image changes always
  require human approval (prompt-injection → code execution risk).
- **Webhook interception:** agent may hold, suppress, or enrich a payload; it cannot
  change destinations.
- **Usage and cost:** raw token usage per call + computed cost (versioned price table);
  rollups per run/job/config/day; budgets checked before each call. Agents can never
  raise their own budgets (human-only scope).
- **Sessions:** full transcripts by default, secrets redacted before storage and
  before sending to providers, separate read scope, retention policy, opt-out.
- **Sources:** configs, skills, and definitions load through one source trait (file;
  later DB and pinned HTTP). The version/hash used is recorded per run/invocation.

## Open questions
- _None blocking phase 1._ Later: DAG semantics; runner-side agent.
- Exact secrets model (needed for redaction before phase 2).
- Agent skills: global only, or can a job definition bundle/reference its own skills?
  Config file format (YAML for consistency with job definitions?).

Settled: all Rust (controller + runner); runners ↔ controller only; controller is sole
DB writer and serves the API + realtime stream; step execution modes and control
surfaces above; YAML definitions (linear first, DAG-ready); Postgres. See `docs/roadmap.md` → Notes / decisions.
