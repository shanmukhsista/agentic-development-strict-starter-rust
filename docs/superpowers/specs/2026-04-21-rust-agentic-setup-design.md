# Rust Agentic Development Scaffold — Design Spec

- **Status:** Approved, ready for implementation plan
- **Date:** 2026-04-21
- **Owner:** shanmukh
- **Project directory:** `/Users/shanmukhsista/projects/agentkit`

## 1. Goal

Stand up an empty `agentkit` Rust workspace whose entire purpose is to **make
it impossible for a coding agent (or human) to silently ship bad code.** The
scaffold itself is the deliverable. Any feature work that follows inherits
the guarantees.

"Impossible" is pursued on two axes:

1. **Static enforcement** via the Rust toolchain, clippy, rustfmt, rustdoc,
   cargo-deny, cargo-audit, cargo-udeps, typos, miri, llvm-cov, mutants, and
   pre-commit + CI gates.
2. **Agent rules** that cover the things static tools can't check —
   done-definition, scope discipline, TDD, documentation, dependency
   justification — encoded in `CLAUDE.md` + `.claude/rules/*.md` so they load
   automatically (and path-scoped, so they only enter context when relevant).

## 2. Non-goals

- Picking a product domain. The scaffold is domain-agnostic; `agentkit-core`
  starts empty and grows with real features.
- Async runtime, HTTP client, logging framework, persistence layer —
  **intentionally deferred**. Adding any of those requires a follow-up design
  note so the dependency is deliberate, not accidental.
- Language-level unsafe code. Forbidden at the crate level; a real need
  triggers a proposal document.

## 3. Decisions (from brainstorming)

| Axis                    | Choice                                                                 |
|-------------------------|------------------------------------------------------------------------|
| CLI purpose             | Exploratory — scaffold is the product                                  |
| Workspace layout        | Cargo workspace with `crates/` prefix + `xtask`                        |
| CLI framework           | `clap` v4 derive API                                                   |
| Toolchain strategy      | Stable pinned; nightly used only in CI for miri / udeps / nightly fmt  |
| Error handling          | `thiserror` everywhere (no `anyhow`, no `Box<dyn Error>` in public APIs)|
| Enforcement             | Pre-commit hooks + CI (both layers)                                    |
| Security                | `cargo-deny` + `cargo-audit`                                           |
| Testing                 | `cargo-nextest` + `cargo-llvm-cov` + `insta` + `proptest` + `cargo-mutants` |
| Quality extras          | `typos`, `committed` (conventional commits), `cargo-udeps` (nightly)   |
| CI platform             | GitHub Actions                                                         |
| Agent done-gate         | Evidence-based, zero tolerance (paste `cargo xtask check` tail)        |
| Testing workflow        | TDD required for new code in `-core`                                   |
| Scope discipline        | Strict single-purpose commits; incidentals → `docs/BACKLOG.md`         |

## 4. Repository Layout

```
agentkit/
├─ Cargo.toml                    # workspace manifest; [workspace.lints] inherited
├─ Cargo.lock                    # committed (bin crate → reproducible builds)
├─ rust-toolchain.toml           # pins stable channel + components
├─ rustfmt.toml                  # stable-compatible format rules
├─ rustfmt.nightly.toml          # nightly-only goodies (group_imports, wrap_comments)
├─ clippy.toml                   # thresholds + disallowed-methods
├─ deny.toml                     # cargo-deny policy
├─ typos.toml                    # spell-check config
├─ audit.toml                    # cargo-audit allowlist (empty to start)
├─ .cargo/config.toml            # workspace rustflags + cargo aliases
├─ .github/
│  └─ workflows/
│     ├─ ci.yml                  # fmt, clippy, test, coverage, deny, audit, typos, docs
│     ├─ nightly.yml             # miri + udeps + nightly fmt (PR + cron)
│     └─ mutants.yml             # weekly mutation run
├─ .pre-commit-config.yaml       # pre-commit framework config
├─ CLAUDE.md                     # < 200 lines: orientation + non-negotiable rules
├─ AGENTS.md                     # symlink → CLAUDE.md (Codex/Cursor/Aider fallback)
├─ .claude/
│  ├─ settings.json              # permissions allowlist, model defaults
│  ├─ settings.local.json.example
│  └─ rules/
│     ├─ 00-done-gate.md         # always-loaded
│     ├─ 10-scope.md             # always-loaded
│     ├─ 20-commits.md           # always-loaded
│     ├─ rust-style.md           # paths: **/*.rs
│     ├─ errors.md               # paths: **/*.rs
│     ├─ testing.md              # paths: crates/**/*.rs + tests/**
│     ├─ docs.md                 # paths: crates/**/*.rs
│     ├─ dependencies.md         # paths: **/Cargo.toml, deny.toml
│     ├─ lints.md                # paths: **/*.rs
│     ├─ unsafe.md               # paths: **/*.rs
│     └─ ci.md                   # paths: .github/workflows/*.yml, xtask/**/*.rs
├─ docs/
│  ├─ CONTRIBUTING.md            # human-oriented setup + workflow
│  ├─ BACKLOG.md                 # parking lot for out-of-scope observations
│  └─ superpowers/
│     └─ specs/
│        └─ 2026-04-21-rust-agentic-setup-design.md  # this file
├─ crates/
│  ├─ agentkit/                  # bin crate — clap v4 derive, main.rs ≤ 30 lines
│  │  ├─ Cargo.toml
│  │  ├─ src/
│  │  │  ├─ main.rs              # fn main -> Result<(), CliError>; wires Cli::parse
│  │  │  ├─ cli.rs               # #[derive(Parser)] top-level + subcommand dispatch
│  │  │  ├─ error.rs             # CliError (thiserror) + impl Termination
│  │  │  └─ commands/
│  │  │     └─ mod.rs
│  │  └─ tests/
│  │     ├─ cli_help.rs          # insta snapshots of --help output
│  │     └─ cli_version.rs       # insta snapshot of --version
│  ├─ agentkit-core/             # pure lib: domain types, no IO, no async
│  │  ├─ Cargo.toml
│  │  └─ src/
│  │     ├─ lib.rs               # #![forbid(unsafe_code)] crate attrs
│  │     └─ error.rs             # core::Error enum
│  └─ agentkit-utils/            # shared helpers (logging init later, error plumbing)
│     ├─ Cargo.toml
│     └─ src/lib.rs
└─ xtask/                        # dev-task runner (ordinary Rust bin)
   ├─ Cargo.toml
   └─ src/main.rs
```

## 5. Toolchain Pinning

`rust-toolchain.toml`:

```toml
[toolchain]
channel    = "1.86.0"            # bumped deliberately, tracked in CHANGELOG
components = ["rustfmt", "clippy", "rust-src", "rust-analyzer", "llvm-tools-preview"]
profile    = "default"
```

Nightly is installed ad-hoc by the nightly CI workflow via
`dtolnay/rust-toolchain@nightly` with a **date-pinned** nightly (e.g.
`nightly-2026-04-15`) to prevent weekly drift.

MSRV: tracked in each crate's `Cargo.toml` as `rust-version = "1.86"`. CI
runs clippy/tests against the pinned channel; no separate MSRV matrix for
v1.

## 6. Workspace Cargo.toml

```toml
[workspace]
resolver = "2"
members  = ["crates/agentkit", "crates/agentkit-core", "crates/agentkit-utils", "xtask"]

[workspace.package]
edition      = "2024"
rust-version = "1.86"
license      = "MIT OR Apache-2.0"
authors      = ["shanmukh"]
repository   = "https://github.com/shanmukhsista/agentkit"

[workspace.lints.rust]
unsafe_code                   = "forbid"
missing_docs                  = "warn"
missing_debug_implementations = "warn"
missing_copy_implementations  = "warn"
unreachable_pub               = "warn"
unused_must_use               = "deny"
non_ascii_idents              = "deny"
trivial_casts                 = "warn"
trivial_numeric_casts         = "warn"
unused_import_braces          = "warn"
unused_lifetimes              = "warn"
unused_qualifications         = "warn"
rust_2018_idioms              = { level = "deny", priority = -1 }
rust_2024_compatibility       = { level = "warn", priority = -1 }
future_incompatible           = { level = "deny", priority = -1 }
let_underscore                = { level = "deny", priority = -1 }
nonstandard_style             = { level = "deny", priority = -1 }

[workspace.lints.clippy]
all      = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
nursery  = { level = "deny", priority = -1 }
cargo    = { level = "deny", priority = -1 }
# High-signal targeted denies
unwrap_used         = "deny"
expect_used         = "deny"
panic               = "deny"
todo                = "deny"
unimplemented       = "deny"
dbg_macro           = "deny"
print_stdout        = "deny"
print_stderr        = "deny"
mem_forget          = "deny"
unreachable         = "deny"
float_cmp           = "deny"
indexing_slicing    = "deny"
string_slice        = "deny"
lossy_float_literal = "deny"
integer_division    = "warn"
# Pragmatic allow-list (pedantic/nursery noise)
module_name_repetitions = "allow"
missing_errors_doc      = "warn"
missing_panics_doc      = "warn"
# Scaffold crates aren't published yet; re-enable before first crates.io release.
cargo_common_metadata   = "allow"

[workspace.lints.rustdoc]
all                      = { level = "deny", priority = -1 }
missing_crate_level_docs = "warn"
broken_intra_doc_links   = "deny"
private_intra_doc_links  = "deny"
```

Each member crate adds `[lints] workspace = true` to inherit these.

## 7. `.cargo/config.toml`

```toml
[build]
rustflags = ["-D", "warnings"]

[alias]
ck  = "check --workspace --all-targets --all-features --locked"
xt  = "xtask"
ci  = "xtask ci"
```

## 8. `rustfmt.toml`

```toml
edition                  = "2024"
max_width                = 100
use_field_init_shorthand = true
use_try_shorthand        = true
newline_style            = "Unix"
reorder_imports          = true
reorder_modules          = true
```

`rustfmt.nightly.toml` (loaded only by nightly fmt job):

```toml
# Inherit all stable settings, add nightly-only:
imports_granularity = "Crate"
group_imports       = "StdExternalCrate"
wrap_comments       = true
comment_width       = 100
format_code_in_doc_comments = true
format_strings      = true
```

## 9. `clippy.toml`

```toml
cognitive-complexity-threshold = 15
too-many-arguments-threshold   = 5
type-complexity-threshold      = 200
avoid-breaking-exported-api    = false

disallowed-methods = [
  { path = "std::env::set_var", reason = "tests must use a scoped env guard" },
  { path = "std::env::remove_var", reason = "tests must use a scoped env guard" },
]
```

## 10. Per-crate attributes

Every `lib.rs` / `main.rs`:

```rust
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]
```

`agentkit-core/src/lib.rs` is additionally IO-free — enforced by a doc-comment
policy and a clippy custom-disallowed-methods entry for `std::fs`, `std::net`,
`tokio::*` once tokio is added.

**CLI output carve-out.** The workspace denies `print_stdout` / `print_stderr`,
but the bin crate (`crates/agentkit`) owns a tiny `output` module —
`src/output.rs` — which is the **only** place those calls are allowed. The
module exposes `out!` / `err!` macros (or `println_out` / `eprintln_err`
functions) and has two per-site `#[allow(clippy::print_stdout)]` /
`#[allow(clippy::print_stderr)]` with `// Reason: canonical CLI output site`
comments. Every other call site in the binary and libraries uses this module.
The `-core` and `-utils` crates still cannot print — they return data.

## 11. Error handling

- Each crate exposes a single top-level `Error` enum built with `thiserror`.
- Public signatures return `Result<T, crate::Error>`. No `Box<dyn Error>`, no
  `anyhow` anywhere — including the CLI.
- The bin crate's `CliError` implements `std::process::Termination` with
  meaningful exit codes and colored output (via `owo-colors`, not `miette`,
  to keep the dep footprint small).
- Error variants are **precise**: `ConfigNotFound { path: PathBuf }`, not
  `InvalidInput(String)`. The variant name alone tells a caller what happened.
- Conversions: `#[from]` for infallible source-error conversions; explicit
  `.map_err` when additional context is needed.

## 12. Testing stack

| Tool              | Scope                                                      | CI gate                |
|-------------------|------------------------------------------------------------|------------------------|
| `cargo-nextest`   | default test runner                                        | hard fail              |
| `cargo-llvm-cov`  | line + region coverage                                     | ≥ 80 % lines on `main` |
| `insta`           | snapshot tests for CLI output + serialization              | hard fail              |
| `proptest`        | property tests for pure fns in `agentkit-core`             | hard fail              |
| `cargo-mutants`   | mutation testing, weekly scheduled job                     | opens issues           |
| `miri`            | UB check on nightly                                        | hard fail (nightly CI) |

Rules:

- TDD required for new public fns in `agentkit-core`.
- Regression test required *before* any bug fix (separate commit if fix is
  non-trivial).
- `#[ignore]` needs a linked issue in the comment above it.
- No `thread::sleep` in tests. No network in unit tests.

## 13. Security & supply chain

`deny.toml` (sketch — finalised during implementation):

```toml
[graph]
targets = [
  "x86_64-unknown-linux-gnu",
  "x86_64-apple-darwin",
  "aarch64-apple-darwin",
  "x86_64-pc-windows-msvc",
]

[advisories]
version = 2
yanked = "deny"
ignore = []

[licenses]
version = 2
allow = ["MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause",
         "BSD-3-Clause", "ISC", "Unicode-3.0", "Unicode-DFS-2016", "CC0-1.0"]
confidence-threshold = 0.95

[bans]
multiple-versions = "deny"
wildcards         = "deny"
deny = [
  { name = "openssl",     reason = "prefer rustls" },
  { name = "openssl-sys", reason = "prefer rustls" },
  { name = "native-tls",  reason = "prefer rustls" },
]

[sources]
unknown-registry = "deny"
unknown-git      = "deny"
```

`cargo-audit` runs as a fast secondary check on `Cargo.lock`; duplicated work
with `cargo-deny advisories` but cheap insurance.

`cargo-udeps` runs on nightly CI only. Unused deps fail the build.

## 14. Documentation

- Every public item gets a doc comment.
- `# Errors` section required when a fn returns `Result`.
- `# Panics` section required when a fn can panic (panics should be rare
  since clippy denies `panic`, `unwrap`, `expect`, `unreachable`).
- `# Examples` strongly encouraged for public APIs; doc-tests are run in CI.
- CI runs `cargo doc --workspace --all-features --no-deps` with
  `RUSTDOCFLAGS="-D warnings"`.

## 15. Enforcement layers

Ordered from innermost to outermost:

1. **Editor** — rust-analyzer surfaces clippy issues live via the workspace
   lints configuration.
2. **`cargo xtask check`** — one command runs fmt-check, clippy (workspace,
   all-targets, all-features, locked), nextest, docs, typos, deny, audit.
   This is the "done-gate" command agents paste output of.
3. **Pre-commit hook** (`pre-commit` framework) — runs fmt-check, clippy on
   changed crates, nextest on changed crates, typos, committed. Installed
   via `cargo xtask install-hooks`.
4. **Commit-msg hook** — `committed` enforces Conventional Commits.
5. **GitHub Actions CI** — required checks on PRs:
   - `lint` (fmt-check, clippy `-D warnings`, typos, doc build)
   - `test` (nextest + insta + proptest) on Linux, macOS, Windows
   - `coverage` (llvm-cov, threshold 80 % on `main`, informational on PR)
   - `security` (deny + audit)
   - `nightly` (miri, udeps, nightly-fmt-check)
   - `mutants` (weekly, scheduled)

## 16. `xtask` subcommands

```
cargo xtask check          # the done-gate
cargo xtask fmt            # stable rustfmt, then nightly if available
cargo xtask test           # nextest + proptest + insta review loop
cargo xtask coverage       # llvm-cov HTML + threshold check
cargo xtask audit          # cargo-deny + cargo-audit
cargo xtask mutants        # local mutation run (opt-in, slow)
cargo xtask docs           # cargo doc with -D warnings
cargo xtask install-hooks  # install pre-commit + commit-msg hooks
cargo xtask ci             # full CI equivalent locally
```

`xtask` depends on `clap`, `anyhow` (only here — it's not shipped to users),
`xshell` for process orchestration.

## 17. Agent Rules — `CLAUDE.md`

Target: under 200 lines. Always loaded. Full content shown here so the
implementation copies it verbatim:

```markdown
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
```

## 18. Agent Rules — `.claude/rules/*.md`

Every scoped rule uses YAML frontmatter with a `paths:` list. Full contents
(ready to copy during implementation):

### `.claude/rules/00-done-gate.md` (always loaded)

```markdown
# Done-gate

A task is **not done** until:

1. `cargo xtask check` has been executed end-to-end in the current state.
2. Output shows zero warnings and zero failures across fmt, clippy, test,
   doc, typos, deny, audit.
3. You have pasted the tail (last ~40 lines) of that output into your reply.

If you are tempted to say "should pass", stop and actually run it. The
human reviewer treats unpasted output as "not run".
```

### `.claude/rules/10-scope.md` (always loaded)

```markdown
# Scope discipline

- One logical change per commit. One focused outcome per task.
- Out-of-scope findings (typos in other files, dead code, design doubts)
  go to `docs/BACKLOG.md` or a GitHub issue. They do not go into the
  current diff.
- "While I was here" refactors are forbidden unless they are the task.
- If scope creep is structurally required (e.g. the fix only works with a
  rename), STOP and discuss before proceeding.
```

### `.claude/rules/20-commits.md` (always loaded)

```markdown
# Commits

- Conventional Commits format: `type(scope): subject`. Allowed types:
  feat, fix, refactor, docs, test, build, ci, chore, perf, revert.
- Subject ≤ 72 chars, imperative mood, no trailing period.
- Body (if present) explains *why*, not *what*. The diff shows what.
- One logical change per commit. If you're about to write "and also" in
  the body, split the commit.
- Never amend a commit that has been pushed.
- Never `--no-verify`. If the hook is wrong, fix the hook config.
```

### `.claude/rules/rust-style.md`

```markdown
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
```

### `.claude/rules/errors.md`

```markdown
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
```

### `.claude/rules/testing.md`

```markdown
---
paths:
  - "crates/**/*.rs"
  - "**/tests/**/*.rs"
---
# Testing

## TDD (required for new public fns in agentkit-core)
1. Write a failing test (`#[cfg(test)] mod tests` or `tests/` integration).
   Run `cargo nextest run -p <crate>` — see it fail.
2. Implement the minimum code to pass.
3. Add proptest cases for any fn taking non-trivial input shape.
4. Run `cargo xtask check`; commit implementation + tests together.

## Bug fixes
1. Reproduce with a failing regression test first.
2. If the fix is non-trivial, commit the failing test alone so the bug is
   bisectable.
3. Fix. Test goes green. Commit the fix referencing the test.

## Snapshot tests (insta)
- CLI command output, help text, serialized structs.
- `cargo insta review` manually — never `cargo insta accept` blindly.
- Snapshot diffs must be explained in the commit body.

## Property tests (proptest)
- Every pure fn in `agentkit-core` with non-trivial input domain.
- Shrink failing cases to minimal inputs; commit the failure as a named
  regression in `proptest_regressions/`.

## Coverage
- Local: `cargo xtask coverage`. CI gate: 80 % lines on `main`.
- Coverage gaps require either a test or an explicit
  `#[cfg(not(coverage))]` guard with a `// Reason:` comment.

## Forbidden
- `#[ignore]` without a linked issue comment above it.
- `thread::sleep` in tests. Use deterministic clocks / mocks.
- Network access in unit tests (integration tests use `wiremock`).
```

### `.claude/rules/docs.md`

```markdown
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
```

### `.claude/rules/dependencies.md`

```markdown
---
paths:
  - "**/Cargo.toml"
  - "deny.toml"
---
# Dependencies

Before adding a new dependency:

1. **Justify in the commit body.** One sentence each: what, why, why not
   stdlib, why not an existing workspace dep.
2. **License** must match `deny.toml` allowlist. If it doesn't, don't add
   it — propose extending `deny.toml` in a separate spec-level change.
3. **Pin** exact major version; avoid wildcards (deny.toml enforces).
4. **Features**: disable default features, opt in to only what you need.
5. **No duplicate versions** allowed. If adding a dep introduces a dup,
   either bump the other dep or avoid the new one.
6. **No `openssl` / `native-tls`** — use `rustls` stacks.
7. **Workspace hoisting**: if two crates use the same dep, declare it in
   `[workspace.dependencies]` and refer via `dep.workspace = true`.
```

### `.claude/rules/lints.md`

```markdown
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
```

### `.claude/rules/unsafe.md`

```markdown
---
paths:
  - "**/*.rs"
---
# Unsafe code

- Forbidden at workspace level (`unsafe_code = "forbid"`).
- If an unavoidable case arises (FFI, perf-critical SIMD), write a short
  design note in `docs/superpowers/specs/` first describing:
  - what invariant is being upheld manually
  - what tests / miri runs prove it
  - why a safe abstraction is insufficient
- Then the crate in question changes `forbid` → `deny` with a leading
  `// Safety:` docblock on every unsafe block.
- No "just this once" unsafe blocks in a regular feature PR.
```

### `.claude/rules/ci.md`

```markdown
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
```

## 19. `.claude/settings.json`

```json
{
  "permissions": {
    "allow": [
      "Bash(cargo check:*)",
      "Bash(cargo build:*)",
      "Bash(cargo test:*)",
      "Bash(cargo nextest:*)",
      "Bash(cargo clippy:*)",
      "Bash(cargo fmt:*)",
      "Bash(cargo xtask:*)",
      "Bash(cargo doc:*)",
      "Bash(cargo insta:*)",
      "Bash(cargo llvm-cov:*)",
      "Bash(cargo deny:*)",
      "Bash(cargo audit:*)",
      "Bash(cargo udeps:*)",
      "Bash(cargo machete:*)",
      "Bash(cargo mutants:*)",
      "Bash(cargo tree:*)",
      "Bash(typos:*)",
      "Bash(git status)",
      "Bash(git diff:*)",
      "Bash(git log:*)",
      "Bash(git show:*)",
      "Bash(rg:*)"
    ]
  }
}
```

No Claude Code `hooks` block in v1. Git pre-commit hooks already catch bad
commits; a `Stop` hook to enforce the done-gate can be added later if
practice shows the written rule isn't enough.

## 20. Pre-commit configuration

`.pre-commit-config.yaml` (sketch — refined during implementation):

```yaml
repos:
  - repo: local
    hooks:
      - id: cargo-fmt-check
        name: cargo fmt --check
        entry: cargo fmt --all -- --check
        language: system
        pass_filenames: false
      - id: cargo-clippy
        name: cargo clippy
        entry: cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
        language: system
        pass_filenames: false
      - id: cargo-test
        name: cargo nextest (changed crates)
        entry: cargo nextest run --workspace --locked --no-fail-fast
        language: system
        pass_filenames: false
      - id: typos
        name: typos
        entry: typos
        language: system
      - id: committed
        name: committed
        entry: committed --commit-file
        language: system
        stages: [commit-msg]
```

## 21. GitHub Actions workflows

### `ci.yml` (required)

- Triggers: `push` to any branch, `pull_request`.
- Jobs (all on `ubuntu-latest` + matrix for `test`):
  - `lint` — fmt-check, clippy `-D warnings`, typos, rustdoc `-D warnings`.
  - `test` — matrix `[ubuntu-latest, macos-latest, windows-latest]`,
    runs `cargo nextest run --workspace --locked --all-features`.
  - `coverage` — `cargo llvm-cov --workspace --lcov --output-path lcov.info`;
    threshold check 80 % on `main`, informational on PRs.
  - `security` — `cargo deny check` + `cargo audit`.
- All jobs use `Swatinem/rust-cache@v2`.

### `nightly.yml`

- Triggers: `pull_request` + `schedule` daily.
- Pinned nightly toolchain (date-stamped, updated in-repo).
- Jobs:
  - `miri` — `cargo miri nextest run -p agentkit-core`.
  - `udeps` — `cargo +nightly udeps --workspace --all-targets`.
  - `nightly-fmt-check` — `cargo +nightly fmt --all -- --check --config-path rustfmt.nightly.toml`.

### `mutants.yml`

- Trigger: `schedule` weekly + manual `workflow_dispatch`.
- `cargo mutants --workspace --in-diff` (or full on schedule).
- On failure, opens / updates a tracking issue — does not fail the build.

## 22. Implementation order (hand-off to writing-plans)

Proposed phase breakdown (the writing-plans skill will turn this into
stepwise plan):

1. **Bootstrap**: `git init` (done), root `Cargo.toml` workspace, three
   empty crates + xtask, `rust-toolchain.toml`. Sanity check `cargo check`.
2. **Strictness layer**: workspace lints, `.cargo/config.toml`, per-crate
   attributes, `rustfmt.toml`, `clippy.toml`.
3. **xtask MVP**: `check`, `fmt`, `test` subcommands wired to underlying
   tools.
4. **Testing stack**: add nextest config, insta + proptest test-dev-deps,
   a smoke test in each crate; llvm-cov wiring.
5. **Security stack**: `deny.toml`, `audit.toml`; xtask `audit` subcommand.
6. **Quality stack**: `typos.toml`, `cargo-udeps` invocation from xtask.
7. **Pre-commit + commit-msg**: `.pre-commit-config.yaml`, xtask
   `install-hooks`.
8. **Agent rules**: `CLAUDE.md`, `AGENTS.md` symlink, `.claude/rules/*.md`,
   `.claude/settings.json`, `docs/CONTRIBUTING.md`, `docs/BACKLOG.md`.
9. **CI**: `ci.yml`, `nightly.yml`, `mutants.yml`.
10. **Verification**: intentionally introduce a violation in each category
    (unwrap, missing doc, license-banned dep, typo, etc.) and confirm each
    gate catches it. Revert. Tag as `v0.0.1-scaffold`.

## 23. Open questions (non-blocking)

- **Conventional-commit enforcer tool** — `committed` (Rust) vs
  `commitlint` (Node). Spec picks `committed` to stay in the Rust
  ecosystem; plan can revisit if it lacks a feature.
- **Nightly pin cadence** — monthly bump by default; revisit if
  miri/udeps regresses too often.
- **Coverage tool** — `cargo-llvm-cov` is the call. `tarpaulin` is the
  alternative; not chosen because llvm-cov is more accurate and works on
  all 3 OSes.

## 24. Success criteria

Scaffold is considered complete when:

- A fresh clone runs `cargo xtask install-hooks && cargo xtask check`
  successfully on Linux, macOS, Windows.
- Introducing each violation class listed in §22.10 causes a specific gate
  to fail with a clear message.
- Every agent instruction file referenced in §17–§19 exists and is picked
  up by Claude Code (verified with a short prompt that inspects a `.rs`
  file and a `Cargo.toml` and cites the relevant rule names).
- `cargo xtask check` completes in under 60 seconds on a warm cache on a
  modern laptop. (Informational target; not a hard gate.)
