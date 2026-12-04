---
name: handoff
description: Write a session handoff note so a fresh session can continue the work without re-deriving context. Use it when wrapping up a session or a segment of work, before switching topics, when the context window is getting large (well before ~400k tokens), or when the user says "hand off", "wrap up", "let's start a new session", "save where we are", or "write a handoff".
---

# Handoff

batchctrl is built in short sessions so each one starts with a clean, focused
context. A handoff note carries over exactly what the next session needs: what was
done, what's in progress, what's next, and anything that isn't written down
elsewhere yet.

Handoffs live in `temp/handoffs/`, which git ignores, so they're working notes, not
project history. Anything that must last (decisions, plan changes) belongs in
`docs/roadmap.md`, so do step 1 first.

## 1. Update the durable docs first
- `docs/roadmap.md`: tick finished steps, move finished blocks to Done, record
  decisions under "Notes / decisions" with the date, and make sure "Start here"
  names the exact next task.
- `CLAUDE.md` / `docs/`: update if commands, layout, or conventions changed.
- Commit these with the `commit` skill if anything changed.

## 2. Write the handoff
Create `temp/handoffs/<YYYY-MM-DD-HHMM>-<topic>.md` (local time, short kebab-case
topic) with this structure:

```markdown
# Handoff: <topic>

## Summary
One or two sentences: what this session was about and where it ended.

## Done this session
- Commits made (short hash + header), docs updated.

## In progress
- Uncommitted changes (`git status`), half-finished steps, the branch name.

## Next steps
1. The exact next action, specific enough to start without asking.
2. ...

## Open questions / waiting on the user
- Decisions not yet made, with the options discussed.

## Gotchas
- Things learned the hard way: failing commands and fixes, environment quirks,
  approaches tried and rejected (and why).
```

Keep it short and concrete: file paths, commands, commit hashes. Don't repeat what
`docs/roadmap.md` already says; point to it.

## 3. Tell the user
Give the handoff file path and suggest starting a new session. The next session's
start hook prints the roadmap's "Start here" and points to the newest handoff.
