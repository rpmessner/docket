# docket-dnc.37.2 — integration with PR 62

Commit `669b07315087740418e5c8542949f6c146ce8b0b` on merge `480d2c5`. Clean worktree. No push.

Reproduced `go_failure_explains_a_busy_checkout_and_can_retry` returning `None` at the original click. In `crates/docket-window/src/input_tests.rs` moved the Ready card click from (320,155) to (440,205) and asserted the selected ticket is `test-1.1` before clicking Go. The drawer target (860,85) still works. Kept the exact failure and successful retry assertions.

Checked PR 62's other input changes. Approval and limit clicks produced their specific failures and then succeeded on retry. The stale question click reported the changed question. Both unreadable checkout tests passed; neither uses pointer coordinates. Six focused tests passed.

## Native check

Silent Hyprland workspace 15, PID 3680777, isolated runtime `/tmp/dnc372/r2/run`. A temporary local GPUI pointer driver clicked the rendered List tab, row and Mark go without taking desktop focus. Removed the driver and rebuilt the normal binary before the gate. Only the test changed in git.

- `evidence/r2-board-outage.png` and `evidence/r2-list-outage.png`: Offline's missing-folder message and timestamp replaced both screens, with no ticket content or filters.
- `evidence/r2-list.png` and `evidence/r2-go.png`: switched to Harbor, clicked `har-jub.1` from List, confirmed `ListReading`. With a scratch write lock, the drawer showed “Go not saved. Another write has locked this repo. Try again.” under Mark go.
- Removed the scratch lock and closed the window. Final client check found only PID 3644058, runtime `/run/user/1000`, not the scratch runtime.

`scripts/gate.sh` exited 0: 110 window tests, 0 failed; advisories, bans, licenses, sources, lint floor and platform boundary OK; text guard OK (227 tests, 0 expectations); 10 Python tests OK. `docket check`, `git diff --check` and commit hook passed.
