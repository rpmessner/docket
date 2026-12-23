# docket-nwi.34: merge and recapture

Merged `origin/main` with the requested title, `chore(docket-nwi.34): merge main into feat/docket-nwi.34-lapsed-grants`. The worktree is clean. Nothing was pushed.

## Conflict resolutions

| File | Resolution |
| --- | --- |
| `crates/docket-cli/src/capacity.rs` | Kept main's optional admission pin for plain and collision-enforced redeem receipts. Kept `--reason` on `launch-failed`; its existing receipt is unchanged. |
| `crates/docket-cli/src/slots.rs` | Kept main's `pickup_history` and `machine_history` path. Removed the now-unused `standings` wrapper: `stalled` computes standings and lapse counts from one history read. |
| `crates/docket-cli/src/stalled.rs` | Kept main's `ChangedFile`, `changed_files` and forge-footprint path. Added lapse diagnostics without changing `slot_waits`. |
| `crates/docket-cli/tests/slots.rs` | Kept main's held-grant and plain-redeem replay tests and the optional `place`/`ahead`/`held_by` fixture. Retained both lapse regressions. |
| `crates/docket-core/src/slots/history.rs` | Kept main's optional `grant_id` and retained the separate optional `launch_failure_reason`. Older journal lines need neither field. |
| `crates/docket-core/src/slots/reading.rs` | Kept main's replay, build-attempt tracking, first-build retry, collision waits and `held_by`. Lapse summaries read the existing journal and new lines after ranking. The reason is attached only to an accepted `LaunchFailed` event. |

No owner-stop change was added; docket-nwi.46 is not in the merged main revision.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 0836db159140df123a096d70c60f89d0afcfa77d

`evidence/manifest.json` lists all eight recaptured pairs and the dark footer-chip extra. The two Kiln controls were also recaptured. The original capture script ran in private headless Sway at 1198 dark and 658 light, with the original Harbor and Kiln fixtures and crop geometry. A scratch clock shim kept the fake tickets' age labels on the accepted capture day; the capture wrapper waited for project data before sending window commands. Neither changed the application or fixture files. No scratch windows remain.

The main binary reports `harbor-01` as `waiting_for_slot`. The merged binary reports `stalled`, `Grant ran out unused · 3 times`, and count `3` and refusal `expected an unclaimed ticket.` at both ticket and project level. Both keep `slot_waits: [{"ticket":"harbor-01","job":"new"}]`.

### After-to-accepted pixel comparison

AE is the first value printed by `magick compare -metric AE`; the strict count compares 8-bit RGBA pixels. Bounds are inclusive, in crop coordinates. Every changed pixel is inside the existing animated Building ring. Recapturing the **previously accepted binary** changed that same ring in all four crops and nothing else. Main did not cause the differences. The picked stall marks, wording and placement are unchanged.

| After crop | AE | Changed pixels | Location and cause |
| --- | ---: | ---: | --- |
| Board, 1198 dark | 0.29281 | 35 | `(657,12)`–`(667,22)`, Building lane-header ring, different animation frame |
| Stalled List, 1198 dark | 1.37255 | 47 | `(206,105)`–`(216,115)`, Building filter ring, different animation frame |
| Capacity, 1198 dark | 0 | 0 | Identical |
| Project row, 1198 dark | 0 | 0 | Identical |
| Board, 658 light | 2.88497 | 52 | `(535,12)`–`(545,22)`, Building lane-header ring, different animation frame |
| Stalled List, 658 light | 1.00131 | 49 | `(193,103)`–`(203,113)`, Building filter ring, different animation frame |
| Capacity, 658 light | 0 | 0 | Identical |
| Project row, 658 light | 0 | 0 | Identical |
| Footer chip, 1198 dark (extra) | 0 | 0 | Identical |
| Kiln healthy footer, 1198 dark (control) | 0 | 0 | Identical |
| Kiln healthy footer, 658 light (control) | 0 | 0 | Identical |

Kiln's current Before and After footers also have AE 0 at both widths. All 22 refreshed PNGs in `evidence/` match the verified scratch crops byte for byte.

## Checks

- **Main-only red:** `cargo test -p docket-cli --no-default-features --locked --test slots grant_lapse_main_control` on an archive of the pinned main commit, with two scratch tests and no production edits. They reuse the original fixtures and fail at the first observable assertions: `waiting_for_slot` instead of `stalled`, and `unknown option --reason`. The exact typed reason, core and window tests cannot run unchanged on main: main lacks `WaitLine::launch_failure_reason`, `GrantLapses` and `Reading::grant_lapses`. The captured main window also shows Harbor Ready, no Stalled List row and no warning.
- **Merged green:** `cargo test -p docket-cli --no-default-features --locked --test slots --test stalled`: 91 and 33 passed, including both original lapse tests, collision waits, records-pull footprints and first-build retry. The first rerun picked up the archive's cached test executable; after cleaning this worktree's affected Cargo artifacts, the clean rerun ran the original merge tests and passed.
- `cargo test -p docket-core --locked collision`: 15 passed. `cargo test -p docket-core --locked --test collision --test slot_lifecycle`: 5 and 3 passed.
- `cargo test -p docket-core --lib --locked grants_that_lapsed_since_each_projects_last_start`: 1 passed. `cargo test -p docket-window --lib --locked stalled_display`: 7 passed.
- `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`: 14 passed. Pinned bounds held; the widest search reached 414,018 states and 2,741,431 steps. The harness change only supplies `reason: None`; no scenarios, assertions or projection keys changed.
- `CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p docket-cli -p docket-core --all-targets --all-features -- -D warnings` and `cargo fmt --all --check`: exit 0. All Cargo invocations used `nice -n 19` with three build jobs and three test threads. `docket check` and the commit hook returned `valid: true` with checkout warnings.
- The full publish gate was not run or recorded this round, as instructed. No macOS or skills-side launcher check.

## Try it

On this host, `/tmp/nwi34.wO9n11/r4/run-capture after /tmp/nwi34.wO9n11/r4/docket-after` runs the same private native capture with the existing fake journal. Open `/tmp/nwi34.wO9n11/after-1198-board.png` for the Stalled card, footer count, warning and Harbor tab mark. The 658 capture shows the same at narrow width. No browser preview, database or walkthrough applies to this native window.

## Review notes

- **Standards:** Removed the unused wrapper caught by the first compile. No new lifecycle transition, protected-file edit or lint exception. `git diff --check` is clean against the merged main tip; that tip already contains one Markdown hard break flagged when diffed against the branch's first parent.
- **Spec:** Verified the picked views at both widths, the healthy-project control, and the independent CLI slot-wait job kind. No changes to owner-stop behavior or the skills-side caller.
- **Risk:** Grant identity, build-attempt replay and collision admission still use main's paths. The journal reason is optional and recorded after action acceptance. The reason-less release, refused repeat launch failure, exact/unknown collision waits, record-only PR cases and exhaustive collision runs passed. No open Critical or Important findings from the merge review.

The launcher contract additions from round 2 are unchanged:

```json
"stalled": ["project_grant_lapses"],
"stalled.project_grant_lapses": ["count", "launch_failure_reason"],
"stalled.tickets[]": ["grant_lapses"],
"stalled.tickets[].grant_lapses": ["count", "launch_failure_reason"]
```

No interactive test sessions were started. Command terminals `t78z`, `t794`, `t795`, `t79f`, `t79h`, `t79k`, `t79m`, `t79n`, `t79p` and `t79q` have exited.
