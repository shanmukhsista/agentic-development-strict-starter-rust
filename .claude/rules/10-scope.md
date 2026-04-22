# Scope discipline

- One logical change per commit. One focused outcome per task.
- Out-of-scope findings (typos in other files, dead code, design doubts)
  go to `docs/BACKLOG.md` or a GitHub issue. They do not go into the
  current diff.
- "While I was here" refactors are forbidden unless they are the task.
- If scope creep is structurally required (e.g. the fix only works with a
  rename), STOP and discuss before proceeding.
