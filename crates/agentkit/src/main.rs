//! agentkit CLI entry point.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

// Reason: `main` cannot be declared `const fn` (language restriction); the stub
// body triggers clippy::missing_const_for_fn from the nursery group.
#[allow(clippy::missing_const_for_fn)]
fn main() {
    // Real wiring lands in Task 10.
}
