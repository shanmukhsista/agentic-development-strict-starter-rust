---
paths:
  - "**/*.rs"
---
# Unsafe code

- Forbidden at workspace level (`unsafe_code = "forbid"`).
- If an unavoidable case arises (FFI, perf-critical SIMD), write a short
  design note in `docs/superpowers/specs/` first describing:
  - what invariant is being upheld manually
  - what tests / miri runs prove it
  - why a safe abstraction is insufficient
- Then the crate in question changes `forbid` → `deny` with a leading
  `// Safety:` docblock on every unsafe block.
- No "just this once" unsafe blocks in a regular feature PR.
