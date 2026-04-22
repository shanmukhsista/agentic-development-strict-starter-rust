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
    // Reason: Result return is required for future subcommands that produce errors; current single
    // arm is Ok(()) but the signature must stay consistent across all dispatch arms.
    #[allow(clippy::unnecessary_wraps)]
    pub fn run(self) -> Result<(), crate::error::CliError> {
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
