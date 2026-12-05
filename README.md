# batchctrl

A batch job orchestrator: run jobs made of steps written in any language, with full
visibility (status, live logs, history) and control (pause, resume, cancel, rerun a
whole run or individual steps).

> **Status: early development.** Nothing is usable yet. The design and plan are in
> [`docs/`](docs/).

## Goals
- **Any language:** steps run as external processes or containers through a
  language-neutral contract.
- **Durable, authoritative state:** every state change is persisted before it takes
  effect, so pause, resume, and rerun survive controller restarts. Reruns create new
  attempts and never overwrite history.
- **API-first and AI-ready:** everything is controllable through one HTTP API, with a
  CLI and an MCP server built on it, so people, scripts, and AI coding agents all use
  the same interface. An optional AI agent integration (off by default) is planned.
- **Runs where your compute is:** runners as native packages, containers, Kubernetes,
  and later cloud batch services.
- **Secure by default:** authenticated everywhere, least-privilege tokens, and
  everything an AI agent reads treated as untrusted input.

See [`docs/architecture.md`](docs/architecture.md) for the design and
[`docs/roadmap.md`](docs/roadmap.md) for the plan.

## AI-assisted development
This project is built with AI assistance ([Claude Code](https://claude.com/claude-code)).
It is not "vibe coded":

- A human maintainer (a senior software engineer) owns the design, makes every
  architectural decision, and reviews every change before it lands.
- Work happens in small, reviewable increments; decisions and their reasons are
  recorded in [`docs/roadmap.md`](docs/roadmap.md).
- AI-assisted commits carry a `Co-Authored-By` trailer, so the history shows where AI
  was involved.
- Code is held to the same standard regardless of who wrote it: formatting, lints, and
  tests must pass in CI.

## Security
Please report vulnerabilities privately: see [`SECURITY.md`](SECURITY.md).

## License
Licensed under the [Apache License, Version 2.0](LICENSE).
