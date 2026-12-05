# Security policy

## Reporting a vulnerability
Please report security problems **privately**, not in a public issue, pull
request, or discussion.

Use GitHub's private vulnerability reporting:
[**Report a vulnerability**](https://github.com/NebraskaCoder/batchctrl/security/advisories/new)
(or the repository's **Security** tab → **Report a vulnerability**). Only the
maintainer can see the report.

Please include what you found, how to reproduce it, the affected version or
commit, and the impact you expect. If you have a fix in mind, describe it in the
report rather than opening a public pull request.

## What to expect
batchctrl has a single maintainer, so responses are best effort:
- an acknowledgement of your report, usually within a week
- an assessment and, for confirmed issues, a fix developed privately in a
  GitHub security advisory
- credit in the advisory when the fix is published, unless you prefer otherwise

## Supported versions
batchctrl is in early development and has no releases yet. Only the latest
commit on `main` is supported; fixes land there.

## Scope
Security is a core design principle of batchctrl (see `CLAUDE.md` → Core
principles and `docs/coding-standards.md` → Security): authenticated surfaces,
least-privilege tokens, secrets never logged, and untrusted input from runners,
step output, and AI agents. Reports about any of these, the build and CI
pipeline, or dependencies are in scope.
