---
name: commit
description: The only way to create git commits in batchctrl. Use it for every commit, amend, or "save my work", "commit this", "check this in", or "wrap up this step", including commits made mid-way through a feature, docs-only changes, and fixups. It runs the checks, reviews the staged diff, writes a Conventional Commits message with a DCO sign-off and AI co-author trailer, validates it, and gets the human's approval before committing. Direct `git commit` is blocked by a hook.
---

# Commit

Every commit in batchctrl goes through this procedure. It exists because:
- **The history is public and reviewed.** Small, focused commits with clear messages
  are how the maintainer and contributors follow what changed and why.
- **The DCO sign-off is a legal statement** by a human (the Developer Certificate of
  Origin, https://developercertificate.org). When an AI agent commits, the human
  whose name is on the sign-off must approve that commit.
- **One format, enforced everywhere.** `scripts/commit-msg-lint.sh` validates messages
  in the git hook, here, and in CI, so they can't drift.

## Steps

### 1. Check where you are
- `git status` and `git branch --show-current`.
- If the repo has a remote and you're on `main`, stop and create a branch first
  (`<type>/<short-topic>`, e.g. `feat/runner-log-streaming`). Before the repo is on
  GitHub, committing on `main` is fine.

### 2. Run the checks
- If `scripts/check.sh` exists, run it and fix failures before going further.
  A commit should never knowingly break the build.
- **Coverage: at least 95%, and as high as is practical.** `check.sh` fails
  below 95% line coverage. Also look at the coverage figure it prints: if the
  staged change adds code its tests don't reach (error paths included), add
  tests before committing rather than leaning on the margin. SonarQube Cloud
  checks the same thing on the PR's new code (gate: 95%); after CI runs, check
  that figure along with Sonar's issues and hotspots.
- Docs-only commits can skip the Rust checks, but still run
  `scripts/tests/commit-msg-lint.test.sh` if you touched the linter.

### 3. Stage deliberately and review the diff
- Stage specific paths (`git add <paths>`), not everything blindly.
- Read `git diff --cached` in full. Look for:
  - secrets, tokens, `.env` content, personal paths or emails that shouldn't be public
  - leftover debug output, commented-out code, TODOs without an issue
  - unrelated changes: split them into separate commits (one logical change each)
  - missing docs (every public Rust item needs `///` docs) or missing tests
- If something looks wrong, fix it or ask; don't commit around it.

### 4. Write the message to `temp/commit-msg.txt`

```
<type>(<scope>): <summary in imperative mood, no period>

<body: what changed and WHY, wrapped at 72 columns. Explain intent,
trade-offs, and anything a reviewer would otherwise ask about.>

Co-Authored-By: <AI attribution line from the session, only if an AI helped>
Signed-off-by: <git config user.name> <<git config user.email>>
```

Rules (the linter enforces 1–4):
1. **type**: `feat` (new capability), `fix` (bug fix), `docs`, `refactor` (no
   behavior change), `test`, `perf`, `build` (Cargo, deps, packaging), `ci`,
   `chore` (repo housekeeping), `revert`, `style` (formatting only).
2. **scope** (optional, lowercase): the crate or area: `core`, `controller`,
   `runner`, `cli`, `agent`, `web`, `docs`, `ci`, `deps`, `repo`, `claude`
   (Claude Code config, skills, hooks). Omit when a change spans many areas.
3. Header at most 72 characters; add `!` after the type/scope for breaking changes
   and explain the break in the body.
4. Blank line after the header; a `Signed-off-by` trailer for the committer, as
   the **last** line (see step 7 for why).
5. Body explains *why*; the diff already shows *what*. Skip the body only for
   truly self-explanatory changes.
6. Never mention private or unannounced plans; commit messages are public.

Get the sign-off identity with `git config user.name` and `git config user.email`.
Use the AI attribution trailer the session instructions give you, if any.

### 5. Validate
Run `scripts/commit-msg-lint.sh temp/commit-msg.txt` and fix anything it reports.

### 6. Get approval
Show the human the file list (`git diff --cached --stat`) and the full message.
Commit only after they approve, because the sign-off certifies the DCO in their
name. If their latest request was explicitly to commit exactly these changes, that
counts as approval; otherwise ask.

### 7. Commit
```bash
BATCHCTRL_COMMIT_SKILL=1 git commit -s -F temp/commit-msg.txt
```
- `BATCHCTRL_COMMIT_SKILL=1` tells the guard hook this commit came through the skill.
- `-s` adds the sign-off. Git skips it only when the identical line is already the
  *last* trailer, so keep `Signed-off-by` last; any trailer after it (such as
  `Co-Authored-By`) makes git append a duplicate sign-off.
- Never use `--no-verify`; the commit-msg hook is the last line of defense.
- If the hook rejects the message, fix the message and run the commit again.

Then delete `temp/commit-msg.txt` and show `git log -1 --stat`.

## Amending
Same steps, using `git commit --amend -s -F temp/commit-msg.txt` with the marker.
Only amend commits that haven't been pushed; after pushing, make a new commit.

## Examples

**A feature step**
```
feat(runner): stream step stdout and stderr live

The runner now forwards each output line as it is produced instead of
buffering until the step exits, so long-running steps show progress.
Lines are tagged with their stream so the UI can style stderr.

Signed-off-by: Ada Lovelace <ada@example.com>
```

**Docs only**
```
docs: record decision to use YAML job definitions

Signed-off-by: Ada Lovelace <ada@example.com>
```

**Breaking change**
```
feat(core)!: rename RunState::Waiting to RunState::Queued

"Queued" matches the state machine in docs/architecture.md. Stored runs
are migrated by migration 0004.

Signed-off-by: Ada Lovelace <ada@example.com>
```
