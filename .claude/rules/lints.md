---
paths:
  - "**/*.rs"
---
# Lints

- Never `#[allow(...)]` without a `// Reason: ...` comment on the line
  above. The comment must be specific to the site, not generic.
- If a lint is persistently wrong for the project, propose editing the
  workspace lint config via a short spec note — don't scatter `#[allow]`s.
- Don't mass-allow in a module or crate. Per-site allows only.
- `#[expect(...)]` (Rust 1.81+) is preferred when you want the compiler to
  complain if the warning disappears.
