# Commits

- Conventional Commits format: `type(scope): subject`. Allowed types:
  feat, fix, refactor, docs, test, build, ci, chore, perf, revert.
- Subject ≤ 72 chars, imperative mood, no trailing period.
- Body (if present) explains *why*, not *what*. The diff shows what.
- One logical change per commit. If you're about to write "and also" in
  the body, split the commit.
- Never amend a commit that has been pushed.
- Never `--no-verify`. If the hook is wrong, fix the hook config.
