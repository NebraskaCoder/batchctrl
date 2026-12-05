# Development workflow

How work moves from idea to merged code. Contributors' summary: `CONTRIBUTING.md`.

## Sessions and handoffs (working with AI assistants)
Work happens in short, focused sessions so the assistant's context stays small and
sharp.
- **One segment of work per session:** usually one roadmap block, or one step of a
  larger block.
- **Starting:** a session-start hook prints the roadmap's "Start here" section and
  the newest handoff. Read both, plus the docs the task touches.
- **Ending:** when the segment is done, before switching topics, or when the
  session's context grows large (hand off well before ~400k tokens), use the
  `handoff` skill: it updates `docs/roadmap.md` and writes
  `temp/handoffs/<YYYY-MM-DD-HHMM>-<topic>.md`. Then start a new session.
- Handoffs are scratch notes (git ignores `temp/`). Anything that must last goes in
  `docs/roadmap.md` or other docs.

## Planning and staying on track
- `docs/roadmap.md` is the single source of truth for the plan: phases, blocks,
  the current block's step checklist, and dated decisions with reasons.
- Before coding a block, its steps are written into the roadmap and approved by the
  maintainer (`feature-development` skill).
- New ideas go into the roadmap (a later phase or the backlog) instead of being
  started on the spot.
- Architectural and dependency choices are confirmed with the maintainer and
  recorded under "Notes / decisions" before they are built.

## Building a block
Use the `feature-development` skill. In short: plan → explain → small steps
(reuse, small files, rustdoc, tests, checks) → walk through the diff → maintainer
review → commit → update the roadmap. Every block ends in a demo you can run.

## Commits
- Every commit goes through the `commit` skill (a hook blocks raw `git commit` for
  Claude Code). Humans follow the same rules; see `CONTRIBUTING.md`.
- Format: Conventional Commits, `<type>(<scope>): <summary>`, header ≤ 72 chars.
- **DCO sign-off required** (`git commit -s`): the committer certifies the
  Developer Certificate of Origin (https://developercertificate.org).
- AI-assisted commits carry a `Co-Authored-By` trailer for the AI.
- One logical change per commit; the body explains why.
- Validated by `scripts/commit-msg-lint.sh` in the git hook
  (`git config core.hooksPath .githooks`) and in CI for every PR commit.

## Branches and pull requests
- Branch from `main`: `<type>/<short-topic>` (e.g. `feat/runner-log-streaming`).
- Open a PR per block or per reviewable step; the PR description says what, why,
  and how to see it working. The maintainer merges; PRs opened by an AI assistant
  are assigned to the maintainer.
- **Merge method: linear history, never squash.** Each commit is already linted and
  signed off; squash would replace them with a new, unvalidated commit.
  - **The maintainer's PRs:** `scripts/merge-pr.sh <pr>` fast-forwards `main` to the
    PR's head commit. GitHub's "Rebase and merge" re-creates every commit, which
    drops their GPG signatures; pushing the head keeps the exact signed commits, and
    GitHub marks the PR merged. The script stops unless the PR is open, targets
    `main`, and is not from a fork; every required check passed; and
    `scripts/check-ff-signed.sh` confirms a fast-forward of good signatures. It
    asks before pushing (`--yes` skips that). The ruleset still applies to the push.
  - **Contributors' PRs (forks):** "Rebase and merge" on GitHub.

## CI and quality gates
Every PR must pass (`.github/workflows/ci.yml` and `commits.yml`):
- `scripts/check.sh`: MSRV = toolchain, format, Clippy (`-D warnings`), tests, docs
  (`-D warnings`), `cargo-deny`, `shellcheck` (tool versions in `scripts/tool-versions.env`)
- commit lint and DCO check on every PR commit (`scripts/lint-commits.sh` →
  `scripts/commit-msg-lint.sh` with the author's email; no merge commits).
  Dependabot PRs skip only the sign-off rule, judged by the PR author.
- tooling tests (`scripts/tests/`) on Linux, macOS, and Windows
- the runner built and the core and runner tests run on Windows
- SonarQube Cloud quality gate (bugs, vulnerabilities, code smells, duplication,
  coverage on new code). Clippy and LCOV coverage reports come from
  `scripts/sonar-reports.sh`; authentication is secretless (GitHub OIDC), and the
  scan job never runs repo code.

Dependabot proposes weekly grouped updates for Cargo, GitHub Actions, and the Rust
toolchain (`.github/dependabot.yml`). A toolchain bump also needs `rust-version`
in `Cargo.toml` bumped (`check.sh` fails until it is).

## GitHub repository rules (rulesets, not classic branch protection)
A branch ruleset on `main`, defined in `.github/rulesets/main.json` and applied
with `scripts/apply-ruleset.sh` (create or update; safe to rerun). Change the JSON
in a PR, then rerun the script after it merges.
- restrict deletions, block force pushes
- require a pull request before merging (0 required approvals while there is a
  single maintainer; raise later); review threads must be resolved
- require status checks, each tied to the GitHub Actions app so no other source
  can satisfy it: `check.sh (Linux)`, `tooling tests (macos-latest)`,
  `tooling tests (windows-latest)`, `runner (windows-latest)`, `commit lint + DCO`
  (GitHub Actions app), and the SonarQube Cloud quality gate `SonarCloud Code Analysis` (SonarQube Cloud app).
  Fork PRs get no SonarQube analysis (no OIDC token for forks), so for now they
  can't satisfy the gate; revisit when outside contributions arrive.
- require linear history; rebase merging only in the GitHub UI (a fast-forward
  push of a PR head, as `scripts/merge-pr.sh` does, also satisfies the rules)
- no bypass: the rules apply to admins too

Commit message *format* can't be enforced by a ruleset on a personal-account repo
(GitHub's commit metadata rules require an Enterprise organization), so the
commit-lint CI job, as a required status check, enforces it instead.

## Supported development platforms
macOS, Linux, and Windows (Git for Windows / Git Bash, or WSL2). Repo tooling is
bash 3.2+ and `jq`; `.gitattributes` keeps line endings LF everywhere. CI runs the
tooling tests on all three. If bash tooling becomes a burden on Windows, it moves to
a Rust `cargo xtask`.
