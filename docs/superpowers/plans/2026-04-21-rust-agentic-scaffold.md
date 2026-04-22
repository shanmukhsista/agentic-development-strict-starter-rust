# Rust Agentic Scaffold — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stand up the `agentkit` Rust workspace scaffold with maximum static checks, TDD tooling, supply-chain guards, pre-commit/CI enforcement, and agent rules — exactly as described in the approved spec at `docs/superpowers/specs/2026-04-21-rust-agentic-setup-design.md`.

**Architecture:** Cargo workspace (`crates/` prefix + `xtask`), stable-pinned toolchain with nightly CI jobs, `thiserror` everywhere, `clap` v4 derive for the bin. Enforcement in four layers: workspace lints + clippy-deny, pre-commit hook, commit-msg hook, and GitHub Actions CI. Agent rules live in `CLAUDE.md` + `.claude/rules/*.md` with path-scoped loading.

**Tech Stack:** Rust 1.86.0 (edition 2024), clap v4, thiserror, cargo-nextest, cargo-llvm-cov, insta, proptest, cargo-deny, cargo-audit, cargo-udeps, typos, cargo-mutants, miri, pre-commit framework, GitHub Actions, committed (Conventional Commits), xshell (in xtask).

**Authoritative spec:** `docs/superpowers/specs/2026-04-21-rust-agentic-setup-design.md`. When this plan and the spec disagree, the spec wins — open an issue and fix the plan.

---

## Phases

| # | Phase                          | Tasks    |
|---|--------------------------------|----------|
| 1 | Bootstrap the workspace        | 1–3      |
| 2 | Strictness configuration       | 4–8      |
| 3 | Error types & CLI skeleton     | 9–12     |
| 4 | xtask runner                   | 13–16    |
| 5 | Testing stack wiring           | 17–19    |
| 6 | Security & quality toolchain   | 20–22    |
| 7 | Pre-commit & commit-msg hooks  | 23–24    |
| 8 | Agent rules & docs             | 25–27    |
| 9 | CI workflows                   | 28–30    |
| 10| Verification & tag             | 31–32    |

---

## Prerequisites (run once, before Task 1)

- [ ] **Verify toolchain installers are available.**

```bash
rustup --version
cargo --version
git --version
```

Expected: rustup ≥ 1.27, cargo ≥ 1.86 (any channel — `rust-toolchain.toml` will pin the project's channel on first build).

- [ ] **Install non-cargo helpers** (one-time, per developer machine; CI installs its own):

```bash
rustup component add rustfmt clippy rust-src rust-analyzer llvm-tools-preview
cargo install cargo-nextest --locked
cargo install cargo-llvm-cov --locked
cargo install cargo-deny --locked
cargo install cargo-audit --locked
cargo install cargo-mutants --locked
cargo install cargo-insta --locked
cargo install typos-cli --locked
cargo install committed --locked
pipx install pre-commit   # or `brew install pre-commit`
```

`cargo-udeps` is nightly-only and is installed inside the nightly CI job; local developers can add it when needed.

---

# Phase 1 — Bootstrap the workspace

### Task 1: Workspace manifest + toolchain pin

**Files:**
- Create: `Cargo.toml`
- Create: `rust-toolchain.toml`
- Create: `.gitignore`

- [ ] **Step 1: Create `rust-toolchain.toml`.**

```toml
[toolchain]
channel    = "1.86.0"
components = ["rustfmt", "clippy", "rust-src", "rust-analyzer", "llvm-tools-preview"]
profile    = "default"
```

- [ ] **Step 2: Create the workspace `Cargo.toml` with members + shared package metadata. Lints come in Task 4 — keep this file minimal first so `cargo check` succeeds on empty members.**

```toml
[workspace]
resolver = "2"
members  = [
    "crates/agentkit",
    "crates/agentkit-core",
    "crates/agentkit-utils",
    "xtask",
]

[workspace.package]
edition      = "2024"
rust-version = "1.86"
license      = "MIT OR Apache-2.0"
authors      = ["shanmukh"]
repository   = "https://github.com/shanmukhsista/agentkit"

[workspace.dependencies]
# Shared across member crates. Pinned to major to avoid wildcard ban from deny.toml.
clap       = { version = "4", features = ["derive"] }
thiserror  = "1"
insta      = { version = "1", features = ["yaml"] }
proptest   = "1"
owo-colors = "4"
# xtask-only
xshell     = "0.2"
anyhow     = "1"
```

- [ ] **Step 3: Create `.gitignore`.**

```
# Build output
/target
**/target

# Coverage
/lcov.info
/coverage

# Local settings
/.claude/settings.local.json

# Editor
/.idea
/.vscode
```

- [ ] **Step 4: Sanity-check the workspace parses.**

Run:
```bash
cargo metadata --no-deps --format-version 1 >/dev/null
```
Expected: exits 0, no output. (Rustup will download 1.86.0 on first invocation.)

- [ ] **Step 5: Commit.**

```bash
git add Cargo.toml rust-toolchain.toml .gitignore
git commit -m "build: initialize workspace with pinned toolchain"
```

---

### Task 2: Create three empty crates + xtask

**Files:**
- Create: `crates/agentkit/Cargo.toml`
- Create: `crates/agentkit/src/main.rs`
- Create: `crates/agentkit-core/Cargo.toml`
- Create: `crates/agentkit-core/src/lib.rs`
- Create: `crates/agentkit-utils/Cargo.toml`
- Create: `crates/agentkit-utils/src/lib.rs`
- Create: `xtask/Cargo.toml`
- Create: `xtask/src/main.rs`

- [ ] **Step 1: `crates/agentkit-core/Cargo.toml`.**

```toml
[package]
name = "agentkit-core"
version = "0.0.1"
edition.workspace      = true
rust-version.workspace = true
license.workspace      = true
authors.workspace      = true
repository.workspace   = true
description = "Pure domain logic for agentkit. No IO, no async."

[dependencies]
thiserror = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
```

- [ ] **Step 2: `crates/agentkit-core/src/lib.rs`.**

```rust
//! Pure domain logic for agentkit. No IO, no async, no panics in public APIs.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]
```

- [ ] **Step 3: `crates/agentkit-utils/Cargo.toml`.**

```toml
[package]
name = "agentkit-utils"
version = "0.0.1"
edition.workspace      = true
rust-version.workspace = true
license.workspace      = true
authors.workspace      = true
repository.workspace   = true
description = "Shared helpers for the agentkit workspace."

[dependencies]
thiserror = { workspace = true }
```

- [ ] **Step 4: `crates/agentkit-utils/src/lib.rs`.**

```rust
//! Shared helpers for the agentkit workspace.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]
```

- [ ] **Step 5: `crates/agentkit/Cargo.toml`.**

```toml
[package]
name = "agentkit"
version = "0.0.1"
edition.workspace      = true
rust-version.workspace = true
license.workspace      = true
authors.workspace      = true
repository.workspace   = true
description = "agentkit command-line interface."

[[bin]]
name = "agentkit"
path = "src/main.rs"

[dependencies]
agentkit-core  = { path = "../agentkit-core" }
agentkit-utils = { path = "../agentkit-utils" }
clap           = { workspace = true }
thiserror      = { workspace = true }
owo-colors     = { workspace = true }

[dev-dependencies]
insta = { workspace = true }
```

- [ ] **Step 6: `crates/agentkit/src/main.rs` (minimal stub — filled out in Task 10).**

```rust
//! agentkit CLI entry point.

#![forbid(unsafe_code)]

fn main() {
    // Real wiring lands in Task 10.
}
```

- [ ] **Step 7: `xtask/Cargo.toml`.** xtask uses `anyhow` by exception (spec §16: "only here — not shipped to users").

```toml
[package]
name = "xtask"
version = "0.0.1"
edition.workspace      = true
rust-version.workspace = true
license.workspace      = true
publish = false
description = "Internal developer task runner for agentkit."

[[bin]]
name = "xtask"
path = "src/main.rs"

[dependencies]
clap    = { workspace = true }
xshell  = { workspace = true }
anyhow  = { workspace = true }
```

- [ ] **Step 8: `xtask/src/main.rs` (minimal stub — filled out in Task 13).**

```rust
//! Internal developer task runner. Invoke via `cargo xtask <subcommand>`.

fn main() {
    eprintln!("xtask stub — subcommands wired up in Task 13.");
    std::process::exit(2);
}
```

- [ ] **Step 9: Verify the workspace builds.**

Run:
```bash
cargo build --workspace --locked
```
Expected: all four targets compile, no warnings. `Cargo.lock` is written.

- [ ] **Step 10: Commit.**

```bash
git add crates xtask Cargo.lock
git commit -m "build: scaffold empty member crates and xtask"
```

---

### Task 3: Add `cargo xtask` alias so the command exists before implementation

**Files:**
- Create: `.cargo/config.toml`

- [ ] **Step 1: Create `.cargo/config.toml`. We'll add `rustflags` in Task 5; this first cut is just the aliases.**

`cargo xtask` is not a built-in command — the alias must dispatch to the `xtask` crate via `cargo run --package xtask --`. The `--` separates cargo's own args from args forwarded to xtask.

```toml
[alias]
ck    = "check --workspace --all-targets --all-features --locked"
xtask = "run --package xtask --"
xt    = "run --package xtask --"
ci    = "run --package xtask -- ci"
```

- [ ] **Step 2: Confirm the alias resolves.**

Run:
```bash
cargo xtask --help 2>&1 || true
```
Expected: prints the stub message and exits with code 2 (this is the Task 2 stub; real help comes in Task 13).

- [ ] **Step 3: Commit.**

```bash
git add .cargo
git commit -m "build: add cargo aliases for xtask"
```

---

# Phase 2 — Strictness configuration

### Task 4: Workspace-wide lints

**Files:**
- Modify: `Cargo.toml` (append `[workspace.lints.*]` and wire members via `[lints] workspace = true`)
- Modify: `crates/agentkit/Cargo.toml`
- Modify: `crates/agentkit-core/Cargo.toml`
- Modify: `crates/agentkit-utils/Cargo.toml`
- Modify: `xtask/Cargo.toml`

- [ ] **Step 1: Append the lint table to root `Cargo.toml`.**

```toml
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

- [ ] **Step 2: Inherit lints in every member crate. Append to each of the four `Cargo.toml` files:**

```toml
[lints]
workspace = true
```

Apply to: `crates/agentkit/Cargo.toml`, `crates/agentkit-core/Cargo.toml`, `crates/agentkit-utils/Cargo.toml`, `xtask/Cargo.toml`.

- [ ] **Step 3: Run clippy to surface missing-doc warnings we introduced by setting the policy.**

Run:
```bash
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

Expected: likely fails because `xtask/src/main.rs` lacks `missing_docs` compliance or other nits. If so, fix in Step 4.

- [ ] **Step 4: If clippy flagged anything, resolve with real fixes — never `#[allow]`. Typical fixes for this step:**
  - Add a module-level doc comment where missing.
  - Add `#[must_use]` on obvious constructors (none yet — ignore until later tasks).

Re-run Step 3 until it passes with zero output.

- [ ] **Step 5: Commit.**

```bash
git add Cargo.toml crates xtask
git commit -m "build: enable workspace lints (clippy pedantic + nursery + cargo, rustdoc strict)"
```

---

### Task 5: `.cargo/config.toml` rustflags

**Files:**
- Modify: `.cargo/config.toml`

- [ ] **Step 1: Add `[build].rustflags = ["-D", "warnings"]` so every `cargo check` treats warnings as errors.** The final file:

```toml
[build]
rustflags = ["-D", "warnings"]

[alias]
ck    = "check --workspace --all-targets --all-features --locked"
xtask = "run --package xtask --"
xt    = "run --package xtask --"
ci    = "run --package xtask -- ci"
```

- [ ] **Step 2: Verify a fresh build is still clean.**

Run:
```bash
cargo clean
cargo ck
```
Expected: compiles cleanly, no warnings escalated to errors.

- [ ] **Step 3: Commit.**

```bash
git add .cargo/config.toml
git commit -m "build: deny warnings globally via cargo rustflags"
```

---

### Task 6: `rustfmt.toml` + nightly variant

**Files:**
- Create: `rustfmt.toml`
- Create: `rustfmt.nightly.toml`

- [ ] **Step 1: `rustfmt.toml` (stable-compatible).**

```toml
edition                  = "2024"
max_width                = 100
use_field_init_shorthand = true
use_try_shorthand        = true
newline_style            = "Unix"
reorder_imports          = true
reorder_modules          = true
```

- [ ] **Step 2: `rustfmt.nightly.toml` (nightly-only options; CI applies with `--config-path`).**

```toml
edition                     = "2024"
max_width                   = 100
use_field_init_shorthand    = true
use_try_shorthand           = true
newline_style               = "Unix"
reorder_imports             = true
reorder_modules             = true
imports_granularity         = "Crate"
group_imports               = "StdExternalCrate"
wrap_comments               = true
comment_width               = 100
format_code_in_doc_comments = true
format_strings              = true
```

- [ ] **Step 3: Apply and verify.**

Run:
```bash
cargo fmt --all -- --check
```
Expected: no diff. If there is, run `cargo fmt --all` and then re-check.

- [ ] **Step 4: Commit.**

```bash
git add rustfmt.toml rustfmt.nightly.toml
git commit -m "build: add rustfmt config (stable + nightly variants)"
```

---

### Task 7: `clippy.toml`

**Files:**
- Create: `clippy.toml`

- [ ] **Step 1: Write `clippy.toml`.**

```toml
cognitive-complexity-threshold = 15
too-many-arguments-threshold   = 5
type-complexity-threshold      = 200
avoid-breaking-exported-api    = false

disallowed-methods = [
    { path = "std::env::set_var",    reason = "tests must use a scoped env guard" },
    { path = "std::env::remove_var", reason = "tests must use a scoped env guard" },
]
```

- [ ] **Step 2: Verify clippy still runs cleanly (none of our stub code exceeds thresholds).**

Run:
```bash
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```
Expected: zero output.

- [ ] **Step 3: Commit.**

```bash
git add clippy.toml
git commit -m "build: add clippy thresholds and disallowed-methods"
```

---

### Task 8: Harden per-crate attributes

**Files:**
- Modify: `crates/agentkit/src/main.rs`
- Modify: `crates/agentkit-core/src/lib.rs`
- Modify: `crates/agentkit-utils/src/lib.rs`

These files already carry `#![forbid(unsafe_code)]`. Now add the `clippy::unwrap_used` / `expect_used` denies as per-crate redundant safety nets (§10 of the spec: belt-and-suspenders).

- [ ] **Step 1: `crates/agentkit/src/main.rs` — replace entire file with:**

```rust
//! agentkit CLI entry point.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

fn main() {
    // Real wiring lands in Task 10.
}
```

- [ ] **Step 2: Verify lib.rs files already match — core and utils were set up in Task 2 with the same attributes. Re-check them and fix if any drift.**

- [ ] **Step 3: Confirm clippy still passes.**

Run:
```bash
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```
Expected: zero output.

- [ ] **Step 4: Commit.**

```bash
git add crates
git commit -m "build: harden per-crate lint attributes"
```

---

# Phase 3 — Error types & CLI skeleton

### Task 9: `agentkit-core::Error` with tests

**Files:**
- Create: `crates/agentkit-core/src/error.rs`
- Modify: `crates/agentkit-core/src/lib.rs`
- Create: `crates/agentkit-core/tests/error_smoke.rs`

- [ ] **Step 1: Write the failing test first.** `crates/agentkit-core/tests/error_smoke.rs`:

```rust
//! Smoke tests that prove `agentkit_core::Error` is usable as a public error type.

use agentkit_core::Error;

#[test]
fn display_is_stable_for_config_not_found() {
    let err = Error::ConfigNotFound {
        path: "/tmp/missing.toml".into(),
    };
    assert_eq!(err.to_string(), "config file not found: /tmp/missing.toml");
}

#[test]
fn error_is_send_sync_and_static() {
    fn assert_send_sync_static<T: Send + Sync + 'static>() {}
    assert_send_sync_static::<Error>();
}
```

- [ ] **Step 2: Run it — expect compile failure because `Error` doesn't exist yet.**

Run:
```bash
cargo nextest run -p agentkit-core 2>&1 || cargo test -p agentkit-core 2>&1
```
Expected: fails with "unresolved import `agentkit_core::Error`".

- [ ] **Step 3: Implement `crates/agentkit-core/src/error.rs`.**

```rust
//! Public error type for the agentkit-core crate.

use std::path::PathBuf;

use thiserror::Error;

/// All errors returned by `agentkit-core` public APIs.
///
/// Variants are precise by design — the variant name alone tells callers
/// what happened.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Configuration file could not be located at the given path.
    #[error("config file not found: {}", path.display())]
    ConfigNotFound {
        /// Absolute path that was looked up.
        path: PathBuf,
    },
}
```

- [ ] **Step 4: Re-export from `lib.rs`.** Replace `crates/agentkit-core/src/lib.rs` with:

```rust
//! Pure domain logic for agentkit. No IO, no async, no panics in public APIs.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

mod error;

pub use error::Error;

/// Shorthand for `Result<T, agentkit_core::Error>`.
pub type Result<T> = core::result::Result<T, Error>;
```

- [ ] **Step 5: Run the tests — expect pass.**

Run:
```bash
cargo nextest run -p agentkit-core
```
Expected: 2 tests pass.

- [ ] **Step 6: Run full clippy.**

Run:
```bash
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```
Expected: zero output.

- [ ] **Step 7: Commit.**

```bash
git add crates/agentkit-core
git commit -m "feat(core): add Error enum and Result alias"
```

---

### Task 10: CLI `Cli` parser, `CliError`, and `main`

**Files:**
- Create: `crates/agentkit/src/cli.rs`
- Create: `crates/agentkit/src/error.rs`
- Create: `crates/agentkit/src/commands/mod.rs`
- Create: `crates/agentkit/src/output.rs`
- Modify: `crates/agentkit/src/main.rs`

- [ ] **Step 1: `crates/agentkit/src/error.rs` — typed CLI error with `Termination` impl.**

```rust
//! Top-level error type for the `agentkit` CLI.

use std::process::{ExitCode, Termination};

use thiserror::Error;

/// All errors the binary can surface to the process exit boundary.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CliError {
    /// Error originating from the `agentkit-core` crate.
    #[error(transparent)]
    Core(#[from] agentkit_core::Error),
}

impl CliError {
    /// Exit code to return to the shell.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Core(_) => 1,
        }
    }
}

/// Wrapper that lets `main` return `Result<(), CliError>` with a clean exit code.
#[derive(Debug)]
pub struct Exit(pub std::result::Result<(), CliError>);

impl Termination for Exit {
    fn report(self) -> ExitCode {
        match self.0 {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                crate::output::error(&err.to_string());
                ExitCode::from(err.exit_code())
            }
        }
    }
}
```

- [ ] **Step 2: `crates/agentkit/src/output.rs` — the single canonical print site (spec §10 carve-out).**

```rust
//! Canonical CLI output site. This is the only module allowed to call
//! `println!` / `eprintln!` in committed code.

use owo_colors::OwoColorize;

/// Write a line to stdout.
pub fn line(msg: &str) {
    // Reason: canonical CLI output site (spec §10).
    #[allow(clippy::print_stdout)]
    {
        println!("{msg}");
    }
}

/// Write a red-tagged error line to stderr.
pub fn error(msg: &str) {
    // Reason: canonical CLI output site (spec §10).
    #[allow(clippy::print_stderr)]
    {
        eprintln!("{} {msg}", "error:".red().bold());
    }
}
```

- [ ] **Step 3: `crates/agentkit/src/commands/mod.rs` — empty for now, holds subcommand impls as features land.**

```rust
//! Subcommand implementations for the `agentkit` CLI.
//!
//! Each subcommand is its own submodule; `cli.rs` dispatches here.
```

- [ ] **Step 4: `crates/agentkit/src/cli.rs` — clap derive definitions.**

```rust
//! Command-line argument parsing for the `agentkit` CLI.

use clap::{Parser, Subcommand};

/// agentkit command-line interface.
#[derive(Debug, Parser)]
#[command(
    name = "agentkit",
    version,
    about = "agentkit — type-safe Rust scaffold CLI.",
    long_about = None,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Print basic diagnostic information.
    Version,
}

impl Cli {
    /// Execute the parsed command.
    ///
    /// # Errors
    /// Returns [`crate::error::CliError`] if any subcommand fails.
    pub fn run(self) -> std::result::Result<(), crate::error::CliError> {
        match self.command {
            Commands::Version => {
                crate::output::line(&format!(
                    "agentkit {}",
                    env!("CARGO_PKG_VERSION"),
                ));
                Ok(())
            }
        }
    }
}
```

- [ ] **Step 5: `crates/agentkit/src/main.rs` — wire everything together.**

```rust
//! agentkit CLI entry point.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

mod cli;
mod commands;
mod error;
mod output;

use clap::Parser;

use crate::{cli::Cli, error::Exit};

fn main() -> Exit {
    Exit(Cli::parse().run())
}
```

- [ ] **Step 6: Build + smoke-test the binary.**

Run:
```bash
cargo build -p agentkit --locked
./target/debug/agentkit version
```
Expected output: `agentkit 0.0.1`.

- [ ] **Step 7: Full clippy.**

Run:
```bash
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```
Expected: zero output.

- [ ] **Step 8: Commit.**

```bash
git add crates/agentkit
git commit -m "feat(cli): wire clap parser, CliError, output module, and version subcommand"
```

---

### Task 11: `insta` snapshot for `--help`

**Files:**
- Create: `crates/agentkit/tests/cli_help.rs`
- Create: `crates/agentkit/tests/snapshots/cli_help__help_is_stable.snap` (generated)

- [ ] **Step 1: Write the failing snapshot test.** `crates/agentkit/tests/cli_help.rs`:

```rust
//! Snapshot test locking in the shape of `agentkit --help`.

use std::process::Command;

#[test]
fn help_is_stable() {
    let bin = env!("CARGO_BIN_EXE_agentkit");
    let output = Command::new(bin)
        .arg("--help")
        .output()
        .expect("spawn agentkit --help in test — allowed by clippy exceptions for tests");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)
        .expect("agentkit --help produced UTF-8 stdout");
    insta::assert_snapshot!("help_is_stable", stdout);
}
```

Note: `.expect` is allowed in `tests/` per the workspace lint exception — the per-crate `#![deny(clippy::expect_used)]` in `main.rs` does not apply to integration tests (they compile as their own crate). If clippy complains, add `#![allow(clippy::expect_used)]` at the top of this test file with a `// Reason: integration-test plumbing` comment.

- [ ] **Step 2: Run and accept the initial snapshot.**

Run:
```bash
cargo insta test --accept -p agentkit --test cli_help
```
Expected: test passes, snapshot file created under `crates/agentkit/tests/snapshots/`.

- [ ] **Step 3: Verify subsequent runs stay green.**

Run:
```bash
cargo nextest run -p agentkit --test cli_help
```
Expected: pass.

- [ ] **Step 4: Commit.**

```bash
git add crates/agentkit/tests
git commit -m "test(cli): snapshot agentkit --help output"
```

---

### Task 12: First proptest in `-core`

**Files:**
- Modify: `crates/agentkit-core/src/lib.rs`
- Create: `crates/agentkit-core/src/version.rs`
- Create: `crates/agentkit-core/tests/version_props.rs`

Motivation: we need at least one property test to prove the TDD+proptest loop works end-to-end. We introduce a small pure helper (semver-like version compare) as the first real piece of `-core` logic.

- [ ] **Step 1: Write the failing property test.** `crates/agentkit-core/tests/version_props.rs`:

```rust
//! Property tests for the `Version` value type.

use agentkit_core::Version;
use proptest::prelude::*;

fn any_version() -> impl Strategy<Value = Version> {
    (0u32..1024, 0u32..1024, 0u32..1024).prop_map(|(major, minor, patch)| Version {
        major,
        minor,
        patch,
    })
}

proptest! {
    #[test]
    fn equality_is_reflexive(v in any_version()) {
        prop_assert_eq!(v, v);
    }

    #[test]
    fn ordering_is_total(a in any_version(), b in any_version()) {
        let lt = a < b;
        let eq = a == b;
        let gt = a > b;
        prop_assert_eq!(usize::from(lt) + usize::from(eq) + usize::from(gt), 1);
    }
}
```

- [ ] **Step 2: Run — expect compile failure (no `Version`).**

Run:
```bash
cargo nextest run -p agentkit-core --test version_props
```
Expected: "cannot find type `Version`".

- [ ] **Step 3: Implement `crates/agentkit-core/src/version.rs`.**

```rust
//! Semantic version value type (major.minor.patch).

/// A semantic version triple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Version {
    /// Major version component.
    pub major: u32,
    /// Minor version component.
    pub minor: u32,
    /// Patch version component.
    pub patch: u32,
}

impl core::fmt::Display for Version {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}
```

- [ ] **Step 4: Re-export from `lib.rs`.** Final `crates/agentkit-core/src/lib.rs`:

```rust
//! Pure domain logic for agentkit. No IO, no async, no panics in public APIs.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

mod error;
mod version;

pub use error::Error;
pub use version::Version;

/// Shorthand for `Result<T, agentkit_core::Error>`.
pub type Result<T> = core::result::Result<T, Error>;
```

- [ ] **Step 5: Run tests — expect pass.**

Run:
```bash
cargo nextest run -p agentkit-core
```
Expected: all tests pass (including 2 proptest cases run 256 times each by default).

- [ ] **Step 6: Run full clippy.**

Run:
```bash
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```
Expected: zero output. If `integer_division` or similar bites, fix the root cause — don't `#[allow]`.

- [ ] **Step 7: Commit.**

```bash
git add crates/agentkit-core
git commit -m "feat(core): add Version type with proptest coverage"
```

---

# Phase 4 — xtask runner

### Task 13: xtask skeleton with clap + subcommand dispatch

**Files:**
- Modify: `xtask/Cargo.toml` (no change expected; kept as-is)
- Modify: `xtask/src/main.rs`
- Create: `xtask/src/commands/mod.rs`
- Create: `xtask/src/sh.rs`

- [ ] **Step 1: `xtask/src/sh.rs` — thin xshell wrapper.**

```rust
//! xshell helpers shared across xtask subcommands.

use anyhow::{Context, Result};
use xshell::{Shell, cmd};

/// Run a command against the workspace root shell, streaming stdout/stderr.
pub fn run(args: &[&str]) -> Result<()> {
    let sh = Shell::new().context("constructing xshell Shell")?;
    let (head, tail) = args.split_first().context("empty command argv")?;
    cmd!(sh, "{head} {tail...}")
        .run()
        .with_context(|| format!("command failed: {}", args.join(" ")))
}
```

- [ ] **Step 2: `xtask/src/commands/mod.rs` (stubs for every subcommand — filled in Task 14–16).**

```rust
//! Subcommand implementations for `cargo xtask`.

use anyhow::Result;

use crate::sh::run;

pub fn check() -> Result<()> {
    run(&["cargo", "fmt", "--all", "--", "--check"])?;
    run(&[
        "cargo", "clippy", "--workspace", "--all-targets", "--all-features",
        "--locked", "--", "-D", "warnings",
    ])?;
    run(&["cargo", "nextest", "run", "--workspace", "--all-features", "--locked"])?;
    run(&["cargo", "doc", "--workspace", "--all-features", "--no-deps", "--locked"])?;
    run(&["typos"])?;
    run(&["cargo", "deny", "check"])?;
    run(&["cargo", "audit"])?;
    Ok(())
}

pub fn fmt() -> Result<()> {
    run(&["cargo", "fmt", "--all"])?;
    Ok(())
}

pub fn test() -> Result<()> {
    run(&["cargo", "nextest", "run", "--workspace", "--all-features", "--locked"])
}

pub fn coverage() -> Result<()> {
    run(&[
        "cargo", "llvm-cov", "--workspace", "--all-features", "--locked",
        "--html", "--fail-under-lines", "80",
    ])
}

pub fn audit() -> Result<()> {
    run(&["cargo", "deny", "check"])?;
    run(&["cargo", "audit"])?;
    Ok(())
}

pub fn mutants() -> Result<()> {
    run(&["cargo", "mutants", "--workspace", "--in-place", "--timeout", "120"])
}

pub fn docs() -> Result<()> {
    run(&["cargo", "doc", "--workspace", "--all-features", "--no-deps", "--locked"])
}

pub fn install_hooks() -> Result<()> {
    run(&["pre-commit", "install", "--install-hooks"])?;
    run(&["pre-commit", "install", "--hook-type", "commit-msg"])?;
    Ok(())
}

pub fn ci() -> Result<()> {
    check()?;
    coverage()?;
    Ok(())
}
```

- [ ] **Step 3: Replace `xtask/src/main.rs`.**

```rust
//! Internal developer task runner. Invoke via `cargo xtask <subcommand>`.

#![forbid(unsafe_code)]

mod commands;
mod sh;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "xtask", about = "agentkit developer task runner")]
struct Xtask {
    #[command(subcommand)]
    task: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    /// Run the full done-gate: fmt, clippy, test, doc, typos, deny, audit.
    Check,
    /// Apply stable rustfmt across the workspace.
    Fmt,
    /// Run the test suite via nextest.
    Test,
    /// Generate LLVM coverage report (HTML) with a 80% gate.
    Coverage,
    /// Run cargo-deny + cargo-audit.
    Audit,
    /// Run mutation tests (slow).
    Mutants,
    /// Build workspace rustdoc.
    Docs,
    /// Install git pre-commit + commit-msg hooks.
    InstallHooks,
    /// Run the CI-equivalent pipeline locally.
    Ci,
}

fn main() -> Result<()> {
    match Xtask::parse().task {
        Task::Check        => commands::check(),
        Task::Fmt          => commands::fmt(),
        Task::Test         => commands::test(),
        Task::Coverage     => commands::coverage(),
        Task::Audit        => commands::audit(),
        Task::Mutants      => commands::mutants(),
        Task::Docs         => commands::docs(),
        Task::InstallHooks => commands::install_hooks(),
        Task::Ci           => commands::ci(),
    }
}
```

- [ ] **Step 4: Build xtask.**

Run:
```bash
cargo build -p xtask --locked
```
Expected: compiles without warnings.

- [ ] **Step 5: Verify help renders.**

Run:
```bash
cargo xtask --help
```
Expected: shows all nine subcommands.

- [ ] **Step 6: Commit.**

```bash
git add xtask
git commit -m "feat(xtask): wire clap dispatch for all subcommands"
```

---

### Task 14: Validate `cargo xtask fmt` + `check` against current repo state

- [ ] **Step 1: Run fmt.**

Run:
```bash
cargo xtask fmt
git diff --exit-code
```
Expected: no diff (nothing to reformat).

- [ ] **Step 2: Run check — it will fail on steps we haven't installed yet (typos, deny, audit).**

Run:
```bash
cargo xtask check || true
```
Expected: fails on first missing tool (probably `typos`). Document which tool failed; the remaining tasks install each one.

- [ ] **Step 3: Verify fmt + clippy + nextest + doc sub-steps succeed in isolation.**

Run each, expect success:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo nextest run --workspace --all-features --locked
cargo doc --workspace --all-features --no-deps --locked
```

No commit — this task is validation only.

---

### Task 15: Document xtask in `docs/CONTRIBUTING.md` (first pass)

**Files:**
- Create: `docs/CONTRIBUTING.md`

- [ ] **Step 1: Write `docs/CONTRIBUTING.md`.**

```markdown
# Contributing to agentkit

## Prerequisites

```bash
rustup component add rustfmt clippy rust-src rust-analyzer llvm-tools-preview
cargo install cargo-nextest cargo-llvm-cov cargo-deny cargo-audit cargo-mutants cargo-insta typos-cli committed --locked
brew install pre-commit   # or: pipx install pre-commit
```

## One-time setup per clone

```bash
cargo xtask install-hooks
```

## Day-to-day

| Command                    | Purpose                                                   |
|----------------------------|-----------------------------------------------------------|
| `cargo xtask check`        | Full done-gate: fmt, clippy, test, doc, typos, deny, audit |
| `cargo xtask fmt`          | Apply rustfmt                                             |
| `cargo xtask test`         | Run the test suite via nextest                            |
| `cargo xtask coverage`     | HTML coverage report + 80% gate                           |
| `cargo xtask audit`        | Supply-chain checks                                       |
| `cargo xtask mutants`      | Mutation testing (slow)                                   |
| `cargo xtask docs`         | Build rustdoc                                             |

## Before you push

1. `cargo xtask check` must pass.
2. Commit messages follow Conventional Commits (enforced by the commit-msg hook).
3. One logical change per commit.

## Agent-specific guidance

Agents working in this repo read `CLAUDE.md` (loaded every session) and
topic rules under `.claude/rules/`. Human contributors should read those
files too — they document non-negotiable conventions.
```

- [ ] **Step 2: Commit.**

```bash
git add docs/CONTRIBUTING.md
git commit -m "docs: add CONTRIBUTING guide covering xtask workflow"
```

---

### Task 16: `docs/BACKLOG.md` skeleton

**Files:**
- Create: `docs/BACKLOG.md`

- [ ] **Step 1: Write the file.**

```markdown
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

_(empty — seed will accrue over time)_
```

- [ ] **Step 2: Commit.**

```bash
git add docs/BACKLOG.md
git commit -m "docs: add BACKLOG parking-lot file"
```

---

# Phase 5 — Testing stack wiring

### Task 17: `.config/nextest.toml`

**Files:**
- Create: `.config/nextest.toml`

- [ ] **Step 1: Write the nextest config. Strict default profile, `ci` profile with JUnit output.**

```toml
[profile.default]
retries           = 0
failure-output    = "immediate-final"
success-output    = "never"
status-level      = "pass"
slow-timeout      = { period = "30s", terminate-after = 4 }
fail-fast         = false

[profile.ci]
retries           = 0
failure-output    = "immediate-final"
success-output    = "final"
fail-fast         = false

[profile.ci.junit]
path = "nextest-results.xml"
```

- [ ] **Step 2: Verify nextest picks up the config.**

Run:
```bash
cargo nextest run --workspace --all-features --locked
```
Expected: all tests pass; output shows per-test pass lines from `status-level = "pass"`.

- [ ] **Step 3: Commit.**

```bash
git add .config
git commit -m "test: add nextest profiles (default + ci)"
```

---

### Task 18: `cargo xtask coverage` smoke

- [ ] **Step 1: Run coverage.**

Run:
```bash
cargo xtask coverage
```
Expected: HTML report generated under `target/llvm-cov/html/`, 80 % gate passes (scaffold is tiny, all paths covered by proptests and the version subcommand snapshot).

If the gate fails because of uncovered paths in `main.rs`/`cli.rs`, add one integration test that invokes the binary covering each arm, or set `[tool.llvm-cov]` ignore for bin entry-points — prefer the test.

- [ ] **Step 2: Commit only if config changes were needed.** Coverage runs from the existing xtask command; typically no commit is produced here.

---

### Task 19: `insta` review workflow documentation

**Files:**
- Modify: `docs/CONTRIBUTING.md`

- [ ] **Step 1: Append an `Insta snapshots` section to CONTRIBUTING.md.**

```markdown
## Insta snapshots

When a snapshot test fails, review diffs:

```bash
cargo insta review
```

Never run `cargo insta accept` without inspecting the diff — the scope rule
requires that snapshot changes are explained in the commit body.
```

- [ ] **Step 2: Commit.**

```bash
git add docs/CONTRIBUTING.md
git commit -m "docs: document cargo insta review workflow"
```

---

# Phase 6 — Security & quality toolchain

### Task 20: `deny.toml`

**Files:**
- Create: `deny.toml`

- [ ] **Step 1: Write the policy.**

```toml
[graph]
targets = [
    { triple = "x86_64-unknown-linux-gnu" },
    { triple = "x86_64-apple-darwin" },
    { triple = "aarch64-apple-darwin" },
    { triple = "x86_64-pc-windows-msvc" },
]

[advisories]
version         = 2
yanked          = "deny"
ignore          = []

[licenses]
version              = 2
allow = [
    "MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause",
    "BSD-3-Clause", "ISC", "Unicode-3.0", "Unicode-DFS-2016", "CC0-1.0",
]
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

- [ ] **Step 2: Run cargo-deny.**

Run:
```bash
cargo deny check
```
Expected: all four checks (advisories, bans, licenses, sources) pass for the current dep graph.

If a dup-version error appears (likely because clap/syn pulls multiple versions), address by adding a `skip = [...]` entry under `[bans]` with an explicit `// Reason` comment — prefer upgrading deps over skipping.

- [ ] **Step 3: Commit.**

```bash
git add deny.toml
git commit -m "build: add cargo-deny policy"
```

---

### Task 21: `typos.toml`

**Files:**
- Create: `typos.toml`

- [ ] **Step 1: Write config.**

```toml
[default]
# Default dictionary is fine; extend per-project here.

[default.extend-words]
# Project-specific spellings.
agentkit = "agentkit"

[files]
extend-exclude = [
    "target/",
    "Cargo.lock",
    "**/*.snap",
    "proptest_regressions/",
]
```

- [ ] **Step 2: Run typos.**

Run:
```bash
typos
```
Expected: no output, exit 0.

- [ ] **Step 3: Commit.**

```bash
git add typos.toml
git commit -m "build: add typos config"
```

---

### Task 22: `audit.toml`

**Files:**
- Create: `audit.toml`

- [ ] **Step 1: Write an empty allowlist.**

```toml
[advisories]
ignore = []
```

- [ ] **Step 2: Run audit.**

Run:
```bash
cargo audit
```
Expected: "no vulnerabilities found" (subject to current RustSec DB; if any flag, address them or ignore with justification).

- [ ] **Step 3: Commit.**

```bash
git add audit.toml
git commit -m "build: add cargo-audit config"
```

---

# Phase 7 — Pre-commit & commit-msg hooks

### Task 23: `.pre-commit-config.yaml`

**Files:**
- Create: `.pre-commit-config.yaml`

- [ ] **Step 1: Write the hook chain.**

```yaml
default_language_version:
    python: python3

repos:
  - repo: local
    hooks:
      - id: cargo-fmt-check
        name: cargo fmt --check
        entry: cargo fmt --all -- --check
        language: system
        pass_filenames: false
        types: [rust]
      - id: cargo-clippy
        name: cargo clippy
        entry: cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
        language: system
        pass_filenames: false
        types: [rust]
      - id: cargo-nextest
        name: cargo nextest
        entry: cargo nextest run --workspace --all-features --locked --no-fail-fast
        language: system
        pass_filenames: false
        types: [rust]
      - id: typos
        name: typos
        entry: typos
        language: system
      - id: committed
        name: committed (commit message)
        entry: committed --commit-file
        language: system
        stages: [commit-msg]
        pass_filenames: true
```

- [ ] **Step 2: Install hooks via xtask.**

Run:
```bash
cargo xtask install-hooks
```
Expected: `pre-commit install` succeeds; `.git/hooks/pre-commit` and `.git/hooks/commit-msg` exist.

- [ ] **Step 3: Smoke-test the hook.**

Run:
```bash
pre-commit run --all-files
```
Expected: all hooks pass.

- [ ] **Step 4: Commit.**

```bash
git add .pre-commit-config.yaml
git commit -m "build: add pre-commit + commit-msg hook chain"
```

---

### Task 24: `committed` Conventional-Commits config

**Files:**
- Create: `committed.toml`

- [ ] **Step 1: Write `committed.toml`.**

```toml
style          = "conventional"
subject_length = 72
line_length    = 100
merge_commit   = false
no_fixup       = true
no_wip         = true
```

- [ ] **Step 2: Smoke-test.**

Run:
```bash
printf 'feat: test subject\n\nbody that explains why.\n' | committed --commit-file /dev/stdin
```
Expected: exits 0.

- [ ] **Step 3: Commit.**

```bash
git add committed.toml
git commit -m "build: configure committed for Conventional Commits"
```

---

# Phase 8 — Agent rules & docs

### Task 25: `CLAUDE.md` and `AGENTS.md`

**Files:**
- Create: `CLAUDE.md`
- Create: `AGENTS.md` (symlink)

- [ ] **Step 1: Write `CLAUDE.md` verbatim from spec §17.**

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

- [ ] **Step 2: Symlink AGENTS.md.**

Run:
```bash
ln -s CLAUDE.md AGENTS.md
ls -la AGENTS.md
```
Expected: `AGENTS.md -> CLAUDE.md`.

- [ ] **Step 3: Commit.**

```bash
git add CLAUDE.md AGENTS.md
git commit -m "docs: add CLAUDE.md + AGENTS.md symlink"
```

---

### Task 26: `.claude/rules/*.md`

**Files:**
- Create: `.claude/rules/00-done-gate.md`
- Create: `.claude/rules/10-scope.md`
- Create: `.claude/rules/20-commits.md`
- Create: `.claude/rules/rust-style.md`
- Create: `.claude/rules/errors.md`
- Create: `.claude/rules/testing.md`
- Create: `.claude/rules/docs.md`
- Create: `.claude/rules/dependencies.md`
- Create: `.claude/rules/lints.md`
- Create: `.claude/rules/unsafe.md`
- Create: `.claude/rules/ci.md`

- [ ] **Step 1: `.claude/rules/00-done-gate.md`.**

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

- [ ] **Step 2: `.claude/rules/10-scope.md`.**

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

- [ ] **Step 3: `.claude/rules/20-commits.md`.**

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

- [ ] **Step 4: `.claude/rules/rust-style.md`.**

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

- [ ] **Step 5: `.claude/rules/errors.md`.**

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

- [ ] **Step 6: `.claude/rules/testing.md`.**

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

- [ ] **Step 7: `.claude/rules/docs.md`.**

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

- [ ] **Step 8: `.claude/rules/dependencies.md`.**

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

- [ ] **Step 9: `.claude/rules/lints.md`.**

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

- [ ] **Step 10: `.claude/rules/unsafe.md`.**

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

- [ ] **Step 11: `.claude/rules/ci.md`.**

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

- [ ] **Step 12: Commit.**

```bash
git add .claude/rules
git commit -m "docs(claude): add topic-scoped rules tree"
```

---

### Task 27: `.claude/settings.json`

**Files:**
- Create: `.claude/settings.json`

- [ ] **Step 1: Write settings.**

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

- [ ] **Step 2: Commit.**

```bash
git add .claude/settings.json
git commit -m "build(claude): add permissions allowlist for routine cargo/git/rg"
```

---

# Phase 9 — CI workflows

### Task 28: `ci.yml`

**Files:**
- Create: `.github/workflows/ci.yml`

- [ ] **Step 1: Write the workflow.** Pin action versions; the comment next to each SHA gives the tag it maps to so future bumps are deliberate.

```yaml
name: ci
on:
    push:
        branches: [main]
    pull_request:

concurrency:
    group: ci-${{ github.ref }}
    cancel-in-progress: true

env:
    CARGO_TERM_COLOR: always
    RUSTFLAGS: "-D warnings"
    RUST_BACKTRACE: 1

jobs:
    lint:
        runs-on: ubuntu-latest
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248 # stable
            with:
                components: rustfmt, clippy
          - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0
          - run: cargo fmt --all -- --check
          - run: cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
          - name: Install typos
            uses: taiki-e/install-action@7c84fb22b2eb4a29a4c2ea97c33e4dd8c9fd3f4f # v2
            with:
                tool: typos-cli
          - run: typos
          - run: cargo doc --workspace --all-features --no-deps --locked
            env:
                RUSTDOCFLAGS: "-D warnings"

    test:
        strategy:
            fail-fast: false
            matrix:
                os: [ubuntu-latest, macos-latest, windows-latest]
        runs-on: ${{ matrix.os }}
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248 # stable
          - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0
          - uses: taiki-e/install-action@7c84fb22b2eb4a29a4c2ea97c33e4dd8c9fd3f4f # v2
            with:
                tool: cargo-nextest
          - run: cargo nextest run --workspace --all-features --locked --profile ci

    coverage:
        runs-on: ubuntu-latest
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248 # stable
            with:
                components: llvm-tools-preview
          - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0
          - uses: taiki-e/install-action@7c84fb22b2eb4a29a4c2ea97c33e4dd8c9fd3f4f # v2
            with:
                tool: cargo-llvm-cov,cargo-nextest
          - name: Generate coverage
            run: cargo llvm-cov nextest --workspace --all-features --locked --lcov --output-path lcov.info --fail-under-lines 80
          - uses: actions/upload-artifact@b4b15b8c7c6ac21ea08fcf65892d2ee8f75cf882 # v4.4.3
            with:
                name: coverage
                path: lcov.info

    security:
        runs-on: ubuntu-latest
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248 # stable
          - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0
          - uses: taiki-e/install-action@7c84fb22b2eb4a29a4c2ea97c33e4dd8c9fd3f4f # v2
            with:
                tool: cargo-deny,cargo-audit
          - run: cargo deny check
          - run: cargo audit
```

Note: action SHAs above are representative; the implementer should verify each SHA is the current one for the referenced tag before committing. Use `gh api repos/<owner>/<repo>/commits/<tag>` to resolve.

- [ ] **Step 2: Validate YAML locally.**

Run:
```bash
python3 -c "import yaml,sys; yaml.safe_load(open('.github/workflows/ci.yml'))" && echo ok
```
Expected: `ok`.

- [ ] **Step 3: Commit.**

```bash
git add .github/workflows/ci.yml
git commit -m "ci: add primary workflow (lint, test matrix, coverage, security)"
```

---

### Task 29: `nightly.yml`

**Files:**
- Create: `.github/workflows/nightly.yml`

- [ ] **Step 1: Write the workflow.** Nightly is pinned date-stamped — bump in a separate commit.

```yaml
name: nightly
on:
    pull_request:
    schedule:
      - cron: "0 6 * * *"

concurrency:
    group: nightly-${{ github.ref }}
    cancel-in-progress: true

env:
    NIGHTLY: "nightly-2026-04-15"

jobs:
    miri:
        runs-on: ubuntu-latest
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248
            with:
                toolchain: ${{ env.NIGHTLY }}
                components: miri,rust-src
          - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0
          - run: cargo miri setup
          - run: cargo miri test -p agentkit-core

    udeps:
        runs-on: ubuntu-latest
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248
            with:
                toolchain: ${{ env.NIGHTLY }}
          - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0
          - uses: taiki-e/install-action@7c84fb22b2eb4a29a4c2ea97c33e4dd8c9fd3f4f # v2
            with:
                tool: cargo-udeps
          - run: cargo +${{ env.NIGHTLY }} udeps --workspace --all-targets

    nightly-fmt:
        runs-on: ubuntu-latest
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248
            with:
                toolchain: ${{ env.NIGHTLY }}
                components: rustfmt
          - run: cargo +${{ env.NIGHTLY }} fmt --all -- --check --config-path rustfmt.nightly.toml
```

- [ ] **Step 2: Validate YAML.**

Run:
```bash
python3 -c "import yaml,sys; yaml.safe_load(open('.github/workflows/nightly.yml'))" && echo ok
```

- [ ] **Step 3: Commit.**

```bash
git add .github/workflows/nightly.yml
git commit -m "ci: add nightly workflow (miri, udeps, nightly-fmt-check)"
```

---

### Task 30: `mutants.yml`

**Files:**
- Create: `.github/workflows/mutants.yml`

- [ ] **Step 1: Write the workflow.**

```yaml
name: mutants
on:
    schedule:
      - cron: "0 4 * * 1"  # every Monday
    workflow_dispatch:

jobs:
    mutants:
        runs-on: ubuntu-latest
        timeout-minutes: 120
        steps:
          - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
          - uses: dtolnay/rust-toolchain@be73d7920c329f220ce78e0234b8f96b7ae60248 # stable
          - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0
          - uses: taiki-e/install-action@7c84fb22b2eb4a29a4c2ea97c33e4dd8c9fd3f4f # v2
            with:
                tool: cargo-mutants,cargo-nextest
          - run: cargo mutants --workspace --timeout 120 --no-shuffle
            continue-on-error: true
          - uses: actions/upload-artifact@b4b15b8c7c6ac21ea08fcf65892d2ee8f75cf882 # v4.4.3
            if: always()
            with:
                name: mutants-out
                path: mutants.out/
```

- [ ] **Step 2: Validate YAML.**

Run:
```bash
python3 -c "import yaml,sys; yaml.safe_load(open('.github/workflows/mutants.yml'))" && echo ok
```

- [ ] **Step 3: Commit.**

```bash
git add .github/workflows/mutants.yml
git commit -m "ci: add weekly mutation-testing workflow"
```

---

# Phase 10 — Verification & tag

### Task 31: Negative-test every enforcement gate

Purpose: deliberately introduce one violation per category, confirm the relevant gate catches it, then revert. Each sub-step is its own git-stash operation, so no bad code lands on `main`. Do NOT commit the violations.

- [ ] **Step 1: Banned macro — inject `println!` outside `output.rs`.**

```bash
# introduce
printf '\nfn demo_banned() { println!("banned"); }\n' >> crates/agentkit/src/cli.rs
# check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings 2>&1 | tail -20
# expected: clippy errors with "print_stdout" denied
# revert
git restore crates/agentkit/src/cli.rs
```

- [ ] **Step 2: `unwrap()` — inject into `-core`.**

```bash
printf '\n#[allow(dead_code)]\nfn demo() -> u32 { let x: Option<u32> = Some(1); x.unwrap() }\n' >> crates/agentkit-core/src/lib.rs
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings 2>&1 | tail -20
# expected: "unwrap_used" denied
git restore crates/agentkit-core/src/lib.rs
```

- [ ] **Step 3: Missing doc on pub item — add `pub fn undocumented() {}` to `-utils/src/lib.rs`.**

```bash
printf '\npub fn undocumented() {}\n' >> crates/agentkit-utils/src/lib.rs
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings 2>&1 | tail -20
# expected: missing_docs warning promoted to error via -D warnings
git restore crates/agentkit-utils/src/lib.rs
```

- [ ] **Step 4: Typo — introduce `aligment` in a doc comment.**

```bash
sed -i.bak 's|//! Pure domain logic|//! Pure domain aligment logic|' crates/agentkit-core/src/lib.rs
typos || echo "typos caught it"
# expected: "typos caught it" printed
git restore crates/agentkit-core/src/lib.rs
rm -f crates/agentkit-core/src/lib.rs.bak
```

- [ ] **Step 5: Banned license dep — try to add `openssl-sys`.**

```bash
# edit crates/agentkit/Cargo.toml, add `openssl-sys = "0.9"` under [dependencies]
# then:
cargo deny check bans 2>&1 | tail -20
# expected: "banned crate detected: openssl-sys"
# revert
git restore crates/agentkit/Cargo.toml Cargo.lock
```

- [ ] **Step 6: Bad commit message — attempt `git commit -m "fixed stuff"`.**

```bash
echo "" >> docs/BACKLOG.md
git add docs/BACKLOG.md
git commit -m "fixed stuff" 2>&1 || echo "commit-msg hook caught it"
# expected: "commit-msg hook caught it"
git restore --staged docs/BACKLOG.md
git restore docs/BACKLOG.md
```

- [ ] **Step 7: Confirm the happy path.**

```bash
cargo xtask check
```
Expected: green. Paste last ~40 lines into the PR/task description per the done-gate rule.

- [ ] **Step 8: No commit — this task is destructive-test only.** If any gate did NOT catch its violation, open an issue and fix the config before moving on.

---

### Task 32: Tag scaffold release

- [ ] **Step 1: Final `cargo xtask check`.**

Run:
```bash
cargo xtask check
```
Expected: exits 0.

- [ ] **Step 2: Tag.**

```bash
git tag -a v0.0.1-scaffold -m "scaffold: type-safe Rust base with TDD + CI + agent rules"
git show v0.0.1-scaffold --stat
```

- [ ] **Step 3: Push (only if a remote is configured; skip otherwise).**

```bash
git remote | grep -q origin && git push origin main --tags || echo "no remote configured"
```

- [ ] **Step 4: Update BACKLOG with known deferred work.**

Append to `docs/BACKLOG.md`:

```markdown
- **2026-04-21:** Bake in async runtime — needs a design note before `tokio` lands.
- **2026-04-21:** Bake in logging (`tracing`) — needs a design note.
- **2026-04-21:** Decide on a telemetry / metrics stack.
- **2026-04-21:** Decide on HTTP client (`reqwest` + `rustls`) when first external-call feature lands.
```

Commit:
```bash
git add docs/BACKLOG.md
git commit -m "docs: seed BACKLOG with deferred infra decisions"
```

---

## Self-review checklist (the plan author already ran this)

**Spec coverage:**
- §4 repo layout → Tasks 1, 2, 10, 13, 25–30.
- §5 toolchain pin → Task 1.
- §6 workspace lints → Task 4.
- §7 `.cargo/config.toml` → Tasks 3, 5.
- §8 rustfmt → Task 6.
- §9 clippy.toml → Task 7.
- §10 per-crate attrs + CLI output carve-out → Tasks 8, 10.
- §11 error handling → Tasks 9, 10.
- §12 testing stack → Tasks 9, 11, 12, 17, 18, 19.
- §13 cargo-deny → Task 20.
- §14 documentation → Tasks 8, 10, 11, 15.
- §15 enforcement layers → Tasks 13–16, 23, 24, 28–30.
- §16 xtask subcommands → Tasks 13–16.
- §17 CLAUDE.md → Task 25.
- §18 `.claude/rules/*.md` → Task 26.
- §19 `.claude/settings.json` → Task 27.
- §20 pre-commit → Task 23.
- §21 CI workflows → Tasks 28–30.
- §22 implementation order → this plan's phase order matches.
- §23 open questions → acknowledged; committed tool chosen in Task 24.
- §24 success criteria → Task 31 (negative tests) + Task 32 (tag).

**Placeholders:** none.

**Type consistency:** `CliError` / `Exit` / `output::line` / `output::error` / `Cli::run` references match across Tasks 10, 11, 13 and the CLAUDE.md quote in Task 25.

---

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-04-21-rust-agentic-scaffold.md`. Two execution options:

1. **Subagent-Driven (recommended)** — I dispatch a fresh subagent per task, review between tasks, fast iteration. Good fit here: 32 tasks is long, fresh context per task keeps each one sharp.
2. **Inline Execution** — Execute tasks in this session using executing-plans, batch execution with checkpoints for review.

Which approach?
