# temp/

Scratch space that is never committed. Git ignores everything in this folder except
this README.

What goes here:
- `handoffs/`: session handoff notes (`YYYY-MM-DD-HHMM-<topic>.md`), written at the
  end of a work session so the next session can pick up where it left off. See the
  `handoff` skill (`.claude/skills/handoff/SKILL.md`).
- `commit-msg.txt`: the draft commit message used by the `commit` skill.
- Any other temporary files: experiments, logs, generated output you don't want
  in the repo.

Nothing here is backed up or shared. Anything worth keeping belongs in `docs/`.
