# Contributing to batchctrl

Thanks for your interest! batchctrl is in early development; the plan lives in
[`docs/roadmap.md`](docs/roadmap.md). Before starting on something sizable, open an
issue to discuss it so it fits the plan.

## Setup
Supported development platforms: macOS, Linux, and Windows (Git for Windows /
Git Bash, or WSL2).

Prerequisites:
- Git, and bash 3.2 or newer (included with Git for Windows)
- [`jq`](https://jqlang.org/) (`brew install jq`, `apt install jq`,
  `winget install jqlang.jq`)
- Rust via [rustup](https://rustup.rs/). The exact toolchain version is pinned in
  `rust-toolchain.toml`.
- [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny),
  [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov), and
  [`shellcheck`](https://github.com/koalaman/shellcheck) at the versions pinned in
  `scripts/tool-versions.env`. shellcheck: `brew install shellcheck`,
  `apt install shellcheck`, `winget install koalaman.shellcheck`, or a release
  binary. `scripts/check.sh` warns if an installed version differs.

After cloning, run once from the repo root:

```bash
git config core.hooksPath .githooks                     # enable the repo's git hooks
rustup toolchain install                                # install the pinned toolchain
(. scripts/tool-versions.env &&                         # dependency checks, coverage
  cargo install cargo-deny --version "$CARGO_DENY_VERSION" --locked &&
  cargo install cargo-llvm-cov --version "$CARGO_LLVM_COV_VERSION" --locked)
```

Then, before every commit, run the one check (formatting, lints, tests with at
least 95% line coverage, docs, dependency policy, shell script lint, tooling
tests). CI runs the same script:

```bash
scripts/check.sh
```

## How we work
- Development workflow (planning, branches, PRs, CI): [`docs/workflow.md`](docs/workflow.md)
- Coding standards (docs, small files, reuse, errors, security, tests):
  [`docs/coding-standards.md`](docs/coding-standards.md)
- Design and domain terms: [`docs/architecture.md`](docs/architecture.md)

Using Claude Code? The repo ships skills for this workflow: `feature-development`,
`commit`, and `handoff` (in `.claude/skills/`), plus hooks that format Rust files and
route commits through the `commit` skill.

## Commit messages
We use [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <summary>

<body: what and why>

Signed-off-by: Your Name <you@example.com>
```

- **type**: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `build`, `ci`,
  `chore`, `revert`, `style`
- **scope** (optional, lowercase): `core`, `controller`, `runner`, `cli`, `agent`,
  `web`, `docs`, `ci`, `deps`, `repo`, `claude`
- Header at most 72 characters, imperative mood, no trailing period. Use `!` after
  the type/scope for breaking changes.
- One logical change per commit; the body explains why.

The git hook and CI validate this with `scripts/commit-msg-lint.sh`. Before
pushing a branch, check all of its commits the way CI will:

```bash
scripts/lint-commits.sh origin/main HEAD
```

Merge commits are rejected (`main` keeps a linear history): rebase onto `main`
instead of merging it into your branch.

## Developer Certificate of Origin (DCO)
Every commit must be signed off. By signing off you certify the
[Developer Certificate of Origin](https://developercertificate.org/): that you wrote
the contribution or otherwise have the right to submit it under the project's
license. Sign off with:

```bash
git commit -s
```

The `Signed-off-by` email must match the commit's author email. CI checks every
commit in a pull request. To fix a missing sign-off on your last commit:
`git commit --amend -s --no-edit`; on every commit of your branch:
`git rebase --signoff origin/main`. Then force-push your branch. (Pull requests
opened by Dependabot are exempt from the sign-off rule only: a bot cannot
certify the DCO.)

## AI-assisted contributions
AI assistance is welcome, under the same standards as all code: you are responsible
for every line you submit, you must understand and be able to explain it, and the
sign-off is your certification, not the tool's. Add a `Co-Authored-By` trailer for
the AI tool you used.

## Pull requests
- Branch from `main` (`<type>/<short-topic>`), keep PRs focused and reviewable.
- Describe what changed, why, and how to see it working.
- All checks must pass: CI, commit lint/DCO, and the SonarQube Cloud quality gate.
- PRs are merged with rebase merging, so each commit should stand on its own.
  (The maintainer's own PRs land by fast-forwarding `main` to the PR head, which
  keeps their signatures: see `docs/workflow.md`.)

## Security
Report vulnerabilities privately, never in a public issue or PR: see
[`SECURITY.md`](SECURITY.md).

## License
By contributing, you agree that your contributions are licensed under the
[Apache License, Version 2.0](LICENSE).
