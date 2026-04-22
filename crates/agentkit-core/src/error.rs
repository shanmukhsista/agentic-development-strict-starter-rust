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
