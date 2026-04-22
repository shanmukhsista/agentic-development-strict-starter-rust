# agentkit

Rust workspace. Maximum static-check enforcement. Multi-agent friendly.

## Orient yourself
- Crates: `crates/agentkit` (bin, thin), `crates/agentkit-core` (pure lib,
  no IO), `crates/agentkit-utils` (shared helpers).
- Task runner: `cargo xtask <task>`.
- Docs: `docs/superpowers/specs/` (designs), `docs/CONTRIBUTING.md` (human
  guide), `docs/BACKLOG.md` (incidental issues parked from in-scope work).

## Commands you will use constantly
- `cargo xtask check`   — full gate (fmt, clippy, test, doc, typos, deny, audit).
- `cargo xtask test`    — nextest + proptest + insta review loop.
- `cargo xtask fmt`     — rustfmt (stable + nightly when available).
- `cargo xtask coverage`— llvm-cov HTML report, threshold 80 % lines.
- `cargo xtask install-hooks` — pre-commit + commit-msg hooks.

## Non-negotiable rules
(Topic-scoped rules live in `.claude/rules/`; they auto-load when you touch
a matching file. These are the ones that apply to EVERY task.)

1. **Done means green.** Never declare a task complete without running
   `cargo xtask check` and pasting the tail of the output showing zero
   warnings and zero failures. No "should be fine" — paste it.
2. **TDD for new logic in `-core`.** Red test → implement → green. For bugs,
   a failing regression test lands before the fix. No exceptions.
3. **Single-purpose changes.** Spot an unrelated problem? Append it to
   `docs/BACKLOG.md` (or open an issue); do NOT fix it in the current diff.
4. **No `#[allow(...)]` without a `// Reason:` comment** on the line above
   explaining why the lint is wrong for this specific site. Prefer fixing
   the root cause. If a lint rule is persistently wrong for the project,
   propose editing the lint config in a spec — don't silently allow.
5. **Banned in committed code:** `unwrap()`, `expect()` (outside tests),
   `todo!()`, `unimplemented!()`, `dbg!()`, `println!()`, `eprintln!()`.
   The only exception is `crates/agentkit/src/output.rs`, the single
   canonical CLI output site. Everywhere else, return data instead.
6. **Public items get doc comments** with `# Errors` / `# Panics` sections
   where relevant. Rustdoc warnings fail CI.
7. **One commit per logical change.** Conventional Commits format (enforced
   by commit-msg hook). Quality of commit *content* is your job, not the
   hook's.

## When you get stuck
- Lint looks wrong → propose editing `clippy.toml` / workspace lints in a
  spec, don't `#[allow]`.
- Test flakes → open an issue with the seed / logs; don't retry-loop.
  Flakes are bugs.
- Nightly CI breaks → pin a known-good nightly in the workflow, don't skip.
- A new dep feels necessary → read `.claude/rules/dependencies.md` first,
  then propose the addition with justification.

## What this repo deliberately does NOT have (yet)
- No async runtime. Adding `tokio` requires a design note.
- No HTTP client. Adding `reqwest`/`hyper` requires a design note.
- No logging framework. Adding `tracing` requires a design note.
- No persistence / DB. Adding any storage requires a design note.

Absence is deliberate. The scaffold stays domain-agnostic until real
feature work motivates each addition.
