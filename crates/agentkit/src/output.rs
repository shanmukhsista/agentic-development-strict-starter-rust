//! Canonical CLI output site. This is the only module allowed to call
//! `println!` / `eprintln!` in committed code.

use owo_colors::OwoColorize;

/// Write a line to stdout.
pub fn line(msg: &str) {
    // Reason: canonical CLI output site (spec §10).
    #[allow(clippy::print_stdout)]
    {
        println!("{msg}");
    }
}

/// Write a red-tagged error line to stderr.
pub fn error(msg: &str) {
    // Reason: canonical CLI output site (spec §10).
    #[allow(clippy::print_stderr)]
    {
        eprintln!("{} {msg}", "error:".red().bold());
    }
}
