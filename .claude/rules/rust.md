---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Rust rules (summary; full detail and reasons in `docs/coding-standards.md`)
- `///` rustdoc on every public item; `//!` docs on every crate and module. Include
  `# Errors` / `# Panics` sections where they apply and examples where practical.
- Small files: one concept per module, well under ~300 lines. Split as files grow.
  `foo.rs` + `foo/` (no `mod.rs`); thin `lib.rs`/`main.rs`; helpers named for their
  purpose, never `utils.rs` (coding standards §2).
- Reuse before writing: check `core` and existing modules; extract logic on its
  second use. Dependency versions live only in the root `[workspace.dependencies]`.
- No `unsafe`, no `unwrap()`/`expect()` outside tests, no panics in library code.
  Libraries return `thiserror` errors; binaries may use `anyhow` at the edge.
- Never log or format secrets; wrap them in the `core` secret type.
- Validate all external input at the boundary; SQL only through parameterized
  `sqlx` queries; spawn processes with argument vectors, never shell strings.
- No project history in code or config comments: no decision dates, roadmap
  block numbers, or roadmap pointers; say what's missing and why, not when.
- Explain non-obvious Rust to the maintainer when presenting changes.
