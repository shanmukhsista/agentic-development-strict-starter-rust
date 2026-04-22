//! agentkit CLI entry point.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]
// Reason: binary crate — all items are internal; `pub` is used so that
// `redundant_pub_crate` does not conflict with `unreachable_pub` inside
// private modules. Neither lint applies meaningfully in a bin-only crate.
#![allow(unreachable_pub)]

mod cli;
mod commands;
mod error;
mod output;

use clap::Parser;

use crate::{cli::Cli, error::Exit};

fn main() -> Exit {
    Exit(Cli::parse().run())
}
