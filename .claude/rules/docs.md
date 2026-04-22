---
paths:
  - "crates/**/*.rs"
---
# Documentation

- Every public item gets a doc comment. Period.
- `# Errors` section when the fn returns `Result`.
- `# Panics` section when it can panic (should be rare).
- `# Examples` strongly encouraged for public APIs; doc-tests run in CI.
- Crate-level doc (`//! ...`) in `lib.rs` summarizing purpose and the top
  few re-exports.
- No "TODO" or "FIXME" in doc comments; use a BACKLOG entry.
- Broken intra-doc links fail the build. If you rename something, fix the
  references — don't remove them.
