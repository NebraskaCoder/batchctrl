---
name: feature-development
description: How to build any feature, roadmap block, bug fix, or refactor in batchctrl, step by step with the human reviewing along the way. Use it whenever starting or continuing implementation work, such as "start the next block", "implement Block 4", "add pause support", "build the runner's log streaming", "fix this bug", or "continue where we left off", even if the request doesn't say "feature". Covers planning, explaining, small reusable modules, rustdoc, tests, checks, review pauses, committing, and keeping the roadmap current.
---

# Feature development

batchctrl is built slowly and deliberately: the human maintainer reviews every step,
may change decisions, and should understand everything that lands. Optimize for
clarity and reviewability over speed. A finished feature nobody can follow is worse
than half a feature everyone understands.

Read before starting (once per session):
- `docs/roadmap.md`: the "Start here" section and the current block's plan
- the newest file in `temp/handoffs/` if one exists
- `docs/coding-standards.md`, and `docs/architecture.md` for the parts you'll touch

## 1. Plan before code
- Restate the goal in a sentence or two and how it fits the architecture.
- Break the work into **small steps**, each one reviewable in a few minutes and
  ending in something that compiles and, ideally, something you can run and watch.
- Write the plan into `docs/roadmap.md` under the current block as a checklist.
  This is what keeps future sessions on track.
- Call out design choices, security implications, and anything you're unsure about.
- **Wait for the human to approve the plan** before writing code. If they change
  it, update the roadmap first.

## 2. One step at a time
For each step:
1. **Explain first:** what you're about to change, which files, and why. Explain
   non-obvious Rust (ownership, lifetimes, traits, async, error handling) in plain
   terms; the maintainer is an experienced engineer who is new to Rust.
2. **Look for something to reuse** before writing anything new: shared types and
   helpers in `core`, existing modules, workspace dependencies. Extend rather than
   duplicate. If logic is needed a second time, extract it into a shared module.
3. **Write small files:** one concept per module, well under ~300 lines. Split as a
   file grows, not after.
4. **Document as you go:** `///` docs on every public item, `//!` docs on every module
   and crate (see `docs/coding-standards.md`). Docs explain purpose and behavior, not
   just restate the name.
5. **Test it:** unit tests for logic, integration tests for behavior across modules,
   and end-to-end tests of binaries. **Coverage must be at least 95%, and aim as
   high as is practical:** test error paths and edge cases too, not just the
   happy path. This applies both to the workspace's line coverage
   (`scripts/check.sh`) and to SonarQube Cloud's coverage on new code for the PR.
   If a change lowers coverage, add tests before moving on.
6. **Run the checks** (`scripts/check.sh` once it exists) until they pass.
7. **Walk the human through the diff:** a short summary of each file, then pause for
   review. Apply their feedback before moving on.
8. **Commit** with the `commit` skill: one logical change per commit.
9. Tick the step off in the roadmap.

## 3. Finish the block
- Demo it: show the command(s) the human can run to see it working (every block
  ends in something visible).
- Update `docs/roadmap.md`: move the block to Done, record any decisions made along
  the way under "Notes / decisions", and set "Start here" to the next task.
- Update `CLAUDE.md` or `docs/` if commands, layout, or conventions changed.
- Commit the docs update.

## Keep sessions short
Work in segments. When a segment is done, when switching topics, or when the
session's context is getting large (hand off well before ~400k tokens), use the
`handoff` skill and suggest starting a fresh session.

## Things that need the human
- Any architectural or dependency choice not already recorded in `docs/roadmap.md`.
- Anything with security impact: auth, secrets, input from runners or agents,
  executing commands, network exposure.
- Changes to public APIs, the database schema, or the runner protocol.
- Every commit (the `commit` skill asks).
