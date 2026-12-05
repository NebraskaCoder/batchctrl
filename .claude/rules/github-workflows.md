---
paths:
  - ".github/**"
---

# GitHub Actions rules (security-sensitive; workflows run on a public repo)
- Pin third-party actions to a full commit SHA, with the version in a comment.
- Set `permissions:` explicitly per workflow/job, least privilege (default `contents: read`).
- Never use `pull_request_target` with a checkout of PR code; never echo secrets.
- Secrets and `id-token: write` only in the jobs that need them; a job that can get
  a token (e.g. the SonarQube scan via OIDC) must never build or run repo code.
- Reuse `scripts/` (e.g. `scripts/check.sh`, `scripts/commit-msg-lint.sh`) instead of
  duplicating logic in YAML.
