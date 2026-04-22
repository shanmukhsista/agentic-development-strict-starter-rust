---
paths:
  - "**/*.rs"
---
# Rust style

- Edition 2024. `#![forbid(unsafe_code)]` at every crate root.
- Module layout: public items in `lib.rs`/`mod.rs` only re-export; logic
  lives in focused submodules. A module over ~300 lines is a smell.
- Prefer newtypes over primitive obsession: `UserId(Uuid)`, not `Uuid`.
- `#[must_use]` on constructors and on any fn whose return value you'd be
  surprised to see discarded.
- Derive order: `Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord,
  Default, serde::{Serialize, Deserialize}` — stable order makes diffs clean.
- Prefer `impl Trait` returns when the concrete type is an implementation
  detail; return the concrete type when callers need it.
- Impl blocks live near the type definition, not in a different file.
