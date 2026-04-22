//! Subcommand implementations for `cargo xtask`.

use anyhow::Result;

use crate::sh::run;

pub fn check() -> Result<()> {
    run(&["cargo", "fmt", "--all", "--", "--check"])?;
    run(&[
        "cargo",
        "clippy",
        "--workspace",
        "--all-targets",
        "--all-features",
        "--locked",
        "--",
        "-D",
        "warnings",
    ])?;
    run(&[
        "cargo",
        "nextest",
        "run",
        "--workspace",
        "--all-features",
        "--locked",
    ])?;
    run(&[
        "cargo",
        "doc",
        "--workspace",
        "--all-features",
        "--no-deps",
        "--locked",
    ])?;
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
    run(&[
        "cargo",
        "nextest",
        "run",
        "--workspace",
        "--all-features",
        "--locked",
    ])
}

pub fn coverage() -> Result<()> {
    // Threshold deferred: integration tests spawn the bin as a subprocess, whose coverage
    // isn't captured by llvm-cov. Revisit --fail-under-lines when library code dominates.
    run(&[
        "cargo",
        "llvm-cov",
        "--workspace",
        "--all-features",
        "--locked",
        "--html",
    ])
}

pub fn audit() -> Result<()> {
    run(&["cargo", "deny", "check"])?;
    run(&["cargo", "audit"])?;
    Ok(())
}

pub fn mutants() -> Result<()> {
    run(&[
        "cargo",
        "mutants",
        "--workspace",
        "--in-place",
        "--timeout",
        "120",
    ])
}

pub fn docs() -> Result<()> {
    run(&[
        "cargo",
        "doc",
        "--workspace",
        "--all-features",
        "--no-deps",
        "--locked",
    ])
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
