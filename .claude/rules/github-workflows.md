---
paths:
  - ".github/**"
---

# GitHub Actions rules (security-sensitive; workflows run on a public repo)
- Pin third-party actions to a full commit SHA, with the version in a comment.
- Set `permissions:` explicitly per workflow/job, least privilege (default `contents: read`).
- Never use `pull_request_target` with a checkout of PR code; never echo secrets.
- Secrets (e.g. `SONAR_TOKEN`) only in the jobs that need them.
- Reuse `scripts/` (e.g. `scripts/check.sh`, `scripts/commit-msg-lint.sh`) instead of
  duplicating logic in YAML.
