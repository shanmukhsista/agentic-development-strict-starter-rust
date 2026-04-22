---
paths:
  - "**/Cargo.toml"
  - "deny.toml"
---
# Dependencies

Before adding a new dependency:

1. **Justify in the commit body.** One sentence each: what, why, why not
   stdlib, why not an existing workspace dep.
2. **License** must match `deny.toml` allowlist. If it doesn't, don't add
   it — propose extending `deny.toml` in a separate spec-level change.
3. **Pin** exact major version; avoid wildcards (deny.toml enforces).
4. **Features**: disable default features, opt in to only what you need.
5. **No duplicate versions** allowed. If adding a dep introduces a dup,
   either bump the other dep or avoid the new one.
6. **No `openssl` / `native-tls`** — use `rustls` stacks.
7. **Workspace hoisting**: if two crates use the same dep, declare it in
   `[workspace.dependencies]` and refer via `dep.workspace = true`.
