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
