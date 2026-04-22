---
paths:
  - ".github/workflows/*.yml"
  - "xtask/**/*.rs"
---
# CI changes

- Any CI change must preserve the existing required checks unless a spec
  explicitly removes one.
- New jobs pin action versions by SHA (not tag) — tags are mutable.
- Use `Swatinem/rust-cache` for every Rust job.
- Nightly jobs pin a date-stamped nightly (e.g. `nightly-2026-04-15`),
  bumped deliberately in a separate commit.
- xtask subcommands have the same name as the CI job that invokes them —
  no drift between "what runs locally" and "what runs in CI".
- New checks run locally in `cargo xtask check` before being added to CI.
