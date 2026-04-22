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
