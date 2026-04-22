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
