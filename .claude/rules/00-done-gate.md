# Done-gate

A task is **not done** until:

1. `cargo xtask check` has been executed end-to-end in the current state.
2. Output shows zero warnings and zero failures across fmt, clippy, test,
   doc, typos, deny, audit.
3. You have pasted the tail (last ~40 lines) of that output into your reply.

If you are tempted to say "should pass", stop and actually run it. The
human reviewer treats unpasted output as "not run".
