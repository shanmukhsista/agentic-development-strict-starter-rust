---
paths:
  - "crates/**/*.rs"
  - "**/tests/**/*.rs"
---
# Testing

## TDD (required for new public fns in agentkit-core)
1. Write a failing test (`#[cfg(test)] mod tests` or `tests/` integration).
   Run `cargo nextest run -p <crate>` — see it fail.
2. Implement the minimum code to pass.
3. Add proptest cases for any fn taking non-trivial input shape.
4. Run `cargo xtask check`; commit implementation + tests together.

## Bug fixes
1. Reproduce with a failing regression test first.
2. If the fix is non-trivial, commit the failing test alone so the bug is
   bisectable.
3. Fix. Test goes green. Commit the fix referencing the test.

## Snapshot tests (insta)
- CLI command output, help text, serialized structs.
- `cargo insta review` manually — never `cargo insta accept` blindly.
- Snapshot diffs must be explained in the commit body.

## Property tests (proptest)
- Every pure fn in `agentkit-core` with non-trivial input domain.
- Shrink failing cases to minimal inputs; commit the failure as a named
  regression in `proptest_regressions/`.

## Coverage
- Local: `cargo xtask coverage`. CI gate: 80 % lines on `main`.
- Coverage gaps require either a test or an explicit
  `#[cfg(not(coverage))]` guard with a `// Reason:` comment.

## Forbidden
- `#[ignore]` without a linked issue comment above it.
- `thread::sleep` in tests. Use deterministic clocks / mocks.
- Network access in unit tests (integration tests use `wiremock`).
