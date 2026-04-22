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
pub struct Exit(pub Result<(), CliError>);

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
