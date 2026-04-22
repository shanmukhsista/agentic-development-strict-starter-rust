//! Pure domain logic for agentkit. No IO, no async, no panics in public APIs.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

mod error;

pub use error::Error;

/// Shorthand for `Result<T, agentkit_core::Error>`.
pub type Result<T> = core::result::Result<T, Error>;
