---
paths:
  - "**/*.rs"
---
# Error handling

- `thiserror` everywhere. No `anyhow` in crate code; no `Box<dyn Error>`
  in public signatures.
- Each crate has a single top-level `Error` enum (split by module if it
  grows past ~15 variants).
- Variants are precise: `ConfigNotFound { path: PathBuf }`, not
  `InvalidInput(String)`. The variant name alone should tell the caller
  what happened.
- `#[from]` for plain conversions; explicit `.map_err` when you need to
  attach context.
- Banned in committed code: `unwrap()`, `expect()` (outside tests),
  `todo!()`, `unimplemented!()`, `unreachable!()`.
- The bin crate's top-level error implements `Termination` with meaningful
  exit codes.
- Panics are bugs. Document the rare unavoidable ones in `# Panics` sections.
