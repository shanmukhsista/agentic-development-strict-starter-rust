# Backlog

Parking lot for observations that are out of scope for the current task.
Entries are added by agents and humans under the scope-discipline rule
(see `.claude/rules/10-scope.md`). Promote entries to issues or to a spec
when they are ready to be worked on.

## Format

Each entry:

- **Date (YYYY-MM-DD):** one-line description.
  - Context: where you noticed it (file, commit, PR).
  - Why not now: what the current scope was.

## Entries

- **2026-04-21:** Re-enable `--fail-under-lines 80` on `cargo xtask coverage`.
  - Context: `xtask/src/commands/mod.rs` `coverage()`.
  - Why not now: scaffold-stage code is mostly integration-tested through a
    spawned bin subprocess; llvm-cov instruments the test harness but not the
    spawned binary, so line coverage reads ~2 % despite integration tests passing.
    Restore the gate once feature logic lives in library crates where tests hit
    the instrumented code directly.
- **2026-04-21:** Bump pinned toolchain past 1.86.0 when upstream tooling
  (cargo-llvm-cov 0.8+ requires rustc 1.87) forces it; local install currently
  pinned to cargo-llvm-cov 0.6.21.
- **2026-04-21:** Restore full advisory scanning. Two blockers both on the
  pinned rustc 1.86.0:
    - `cargo deny check advisories` (via cargo-deny 0.18) panics on CVSS 4.0
      entries added to the 2026-01-14 advisory-DB refresh; cargo-deny 0.19+
      fixes this but needs rustc 1.87+.
    - `cargo audit` (0.22.1) fails to build `aws-lc-sys` on this macOS/Xcode
      combination. Older versions may avoid aws-lc-sys but haven't been tested.
  Until resolved, `cargo xtask audit` + `check` run only
  `cargo deny check bans licenses sources`. No advisory scanner is active.
  Revisit as soon as we bump the toolchain.
- **2026-04-21:** Baked-in infra decisions deferred until feature work asks:
  async runtime (`tokio`), HTTP client (`reqwest` + `rustls`), logging
  (`tracing`), persistence / DB. Each requires a design note in
  `docs/superpowers/specs/` before addition.
- **2026-04-21:** `deny.toml` license allowlist emits `license-not-encountered`
  warnings (harmless) because the scaffold graph is minimal; the allowed set
  is pre-approved for future deps. Trim or leave be when feature crates land.
- **2026-04-21:** `cargo xtask mutants` depends on `cargo-mutants`; not yet
  verified locally. First real mutation run happens when `-core` grows logic.
