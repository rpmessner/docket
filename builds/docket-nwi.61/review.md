# Review: docket-nwi.61

Coordinator t805, 2026-12-25. `report.md`, head `68e715e2`. Accepted.

- The dead check is conservative. It needs all of these: a live terminal, no status, a foreground that is a known shell whose argv equals the terminal's single-element argv, an age of 5 minutes or more, and a loop record at `build`. Every unclear case reads Building.
- Checked a live restored shell (t2pm): argv `['/usr/bin/zsh']`, the same in the foreground, and its status is null. That matches the check.
- `read_loop(cwd, id)` resolves the main checkout from the worktree folder through `build_path`, so builds in other repos read their own loop records.
- Slot rule: a dead build gives its slot back at once, by the existing idle path. No grant or model change was needed, and a build at the coordinator's publish stage keeps counting.
- Pickup is reused as `build_error`, so the versioned contract is unchanged. The window shows the build under Attention, an existing state with no new look.
- Gates: verify-slots and gate.sh ok. Publish reruns both.
