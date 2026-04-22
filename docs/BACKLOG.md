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
