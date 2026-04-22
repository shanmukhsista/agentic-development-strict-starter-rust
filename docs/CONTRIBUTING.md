# Contributing to agentkit

## Prerequisites

```bash
rustup component add rustfmt clippy rust-src rust-analyzer llvm-tools-preview
cargo install cargo-nextest cargo-llvm-cov cargo-deny cargo-audit cargo-mutants cargo-insta typos-cli committed --locked
brew install pre-commit   # or: pipx install pre-commit
```

## One-time setup per clone

```bash
cargo xtask install-hooks
```

## Day-to-day

| Command                    | Purpose                                                   |
|----------------------------|-----------------------------------------------------------|
| `cargo xtask check`        | Full done-gate: fmt, clippy, test, doc, typos, deny, audit |
| `cargo xtask fmt`          | Apply rustfmt                                             |
| `cargo xtask test`         | Run the test suite via nextest                            |
| `cargo xtask coverage`     | HTML coverage report + 80% gate                           |
| `cargo xtask audit`        | Supply-chain checks                                       |
| `cargo xtask mutants`      | Mutation testing (slow)                                   |
| `cargo xtask docs`         | Build rustdoc                                             |

## Before you push

1. `cargo xtask check` must pass.
2. Commit messages follow Conventional Commits (enforced by the commit-msg hook).
3. One logical change per commit.

## Agent-specific guidance

Agents working in this repo read `CLAUDE.md` (loaded every session) and
topic rules under `.claude/rules/`. Human contributors should read those
files too — they document non-negotiable conventions.

## Insta snapshots

When a snapshot test fails, review diffs:

```bash
cargo insta review
```

Never run `cargo insta accept` without inspecting the diff — the scope rule
requires that snapshot changes are explained in the commit body.
