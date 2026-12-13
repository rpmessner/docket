# docket-dnc.18 — round 2

`43dbbdbc0ba713db35c53429b5a5c11eee53825d` on `27bea03` resolves the Important finding. Moved all eight drawing constants unchanged from `docket-core/src/graph/dashboard.rs` to private constants in `docket-window/src/board.rs`. No lint exceptions or behavior changes. The first report’s recommendation to put drawing sizes in core was wrong.

`scripts/gate.sh` exited 0: 70 Rust tests, 9 Python tests, dependency checks, lint floor and text guard (zero expectations) passed. Log: `/home/rpmessner/dev/utils/docket-board/target/board-r2-gate.log`. `docket check`, diff check and commit hook passed. Worktree clean. Left Ryan’s live window alone; no new visual check.
