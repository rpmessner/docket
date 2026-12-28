# docket-8xg.1: Slot read refactor

Commit `21825724342a291184bcbbdecd20dba43af05c96` on `feat/docket-8xg.1-pause`. The worktree is clean. Nothing was pushed.

`Machine::prepare_projects` in `crates/docket-cli/src/slots.rs` now gathers Git and forge evidence before `read_with` takes the machine lock. It still pins retirements to the earlier journal length. `read_with` still takes the Herdr snapshot, refreshes pauses, ranks, appends, and offers Foreman grants under the same lock. Legacy notifications still run after unlock. No lint allowance or behavior change.

## Verification

Clippy reproduced `too_many_lines` (105/100) before the split. Afterward, all of the following passed with `nice -n 19` and `CARGO_BUILD_JOBS=3`:

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Pass |
| Gate Clippy with `--all-features` and `CARGO_BUILD_WARNINGS=deny` | Pass |
| CLI `slots`, `slot_lock`, `stalled`, `stalled_asks`, `pause`, `connect` | 182 passed |
| Core `slots`, `slots_replay`, `slot_history`, `slot_holds`, `slot_inputs`, `slot_lifecycle`, `slot_pause`, `stalled`, and `--lib slots::` | 114 passed |
| Standalone `cargo test -p docket-cli --no-default-features --locked --test connect` | 13 passed |
| `verify-slots.sh` | 5 exhaustive model tests and 4 CLI lock tests passed |
| `verify-collisions.sh` | 15 passed; the widest search covered 410,204 states and 2,718,835 transitions |

`docket check --json` found no errors and 23 warnings in the build worktree. Logs are in `/var/tmp/docket-8xg.1-r3/`; the baseline Clippy failure is in `/var/tmp/docket-8xg.1-r3-red.log`. This round did not rerun the full workspace gate or recapture the UI.
