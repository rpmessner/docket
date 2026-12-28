# docket-8xg.1: Pause and Resume

## What changed

The owner can pause a ticket or epic without removing approval or stopping an existing build. The reader shows what will wait, who paused the work, and when the pause ends. **Resume** and **Undo** are in the reader. `docket pause ID [--until ID] --owner` and `docket resume ID --owner` use the same record. Moving to Backlog ends the pause; coordinator holds stay separate.

An epic pause covers tickets added later. Pause returns unused start grants under the machine slot lock. A launch that already redeemed its grant and a build that has begun can continue, including finishing rounds and merge. Active builds are counted once per terminal, even when the terminal owns several tickets.

Feature commits: `248dcea9`, `9f0c2486`, `26d7070f`, `11470611`, `2ef3460a`, and `9578e17b`. Nothing was pushed. SSH fetch returned `Permission denied (publickey)`; the shared tracking ref already held the coordinator's requested #655 merge at `c2415b87`, which I merged.

## Evidence

Captured: c2415b8775adfdc17d4bd2d6ef4b1b6fa9778169 9578e17b22cf682e4fc97119d7db35c7a82d4fe3

Six before and after pairs and `manifest.json` are in `~/dev/utils/docket/builds/docket-8xg.1/evidence/`. Both binaries ran in private headless Sway with the same 1600 px light window and fictional ferry project. Compared to option A pinned at `e7e567a547fa67b0c3bfc8468da4a05614e2cb6c`:

| Change | Difference from option A |
| --- | --- |
| `ticket-approved-1600` | None; pixel-identical. |
| `pause-question-1600` | Only the approved wording change. A says “The printable timetable also waits. Your approval stays.” The after crop says “Also waits: Publish the printable timetable. Your approval stays.” The counts, controls, and layout match. |
| `epic-paused-1600` | None; pixel-identical. |
| `ticket-paused-1600` | None; pixel-identical. |
| `paused-until-1600` | None; pixel-identical. |
| `resumed-1600` | None; pixel-identical. |

The capture driver clicked the real **Pause epic**, **Cancel**, **Resume**, and **Undo** controls and checked the record after each action. The GPUI test typed in the completion picker and chose a matching ticket. Capture terminals `t1082` and `t108j` exited 0. Logs: `/var/tmp/docket-8xg.1-pause/merge-before.log` and `/var/tmp/docket-8xg.1-pause/verified-head-capture.log`. No scratch windows or child agents remain.

Red runs showed the missing owner command, an unclaimed row under a paused epic, an unused grant retained by paused work, the missing reader action, and successful redemption of an old grant after Pause and Resume. Green tests cover those failures. Focused checks on the merge round passed 127 slot tests, 33 stalled tests, 4 pause CLI tests, 3 pause core tests, and the contract and guard tests. After the footer fix, 56 reader tests, 6 Chat tests, and 11 help tests passed. Logs are under `/var/tmp/docket-8xg.1-*`. `docket check --json` in the main checkout reported no errors and 30 existing warnings.

## Review notes

- **Standards.** The record and prompt each use a `docket_fsm` table. The full gate caught a long reader method and missing CLI route and help coverage; fixed both. The broader window tests caught a Chat tab-order regression and exposed old footer assertions that assumed Approval was the rightmost action. Pause now follows Chat in keyboard order, and the layout tests check the approved rightmost Pause position and wrapping without overlap.
- **Spec.** Verified the approved six reader states, an owner-only pause and resume, retained approval, Backlog, cross-project completion, and epic coverage of ready, blocked, unapproved, and later tickets. The merge retains the new human `stalled` reader and excludes paused work from its stuck count. The First list, remote owner writes, and the later controls redesign are outside this ticket.
- **Risk.** The enforced CLI test proved that the old grant cannot redeem, even if the owner pauses and resumes before the next capacity poll. Another test proved a paused unfinished start leaves no launch reservation. The finishing-round test still gets a grant after the paused build stops. The machine lock and collision checks passed on the final commit. No open Critical or Important findings in this diff. Installation still depends on updated consumers declaring v3; I did not test installation on the owner's machine.

## Dispatch changes

Contract v3 adds `pickup: "paused"` and optional `pause: {ticket, by, at, until}` to `ready --go --json`. `ticket` is the source ticket or epic, `by` is `owner`, and `until` is a ticket or epic ID or `null` for manual Resume. Paused rows can be blocked or unapproved. `stalled --json` adds the same `pause` object to `tickets[]` and `accounted.kind: "paused"` for dormant work. Active or finishing work retains its existing pickup or account alongside the pause. `pause` and `resume` are in the command inventory and return z06's `owner_only` refusal to agents.

`go-state.py` must accept `paused` and skip it as a new start, hidden Go mark, stalled item, or hold to release. Its legacy fallback should exclude `accounted.kind == "paused"` from `go_outside_queue`. `launch.py` should explain a paused new or sibling start without blocking finishing rounds that already have build evidence. Test and update the Dispatch launcher and guard declarations to v3 before installing Docket. No skills files changed here.

## Try it

In a scratch project in the candidate Docket build, open an approved epic with one running child and at least one child that has not started. Click **Pause** beside **Approval**. Confirm the counts, then click **Pause epic**. Approval stays, the running child reads **Building**, and the others read **Paused**. Click **Resume**, then **Undo** to restore the pause. Choose another ticket under **Pause until** to try automatic expiry.

No browser preview, database, walkthrough JSON, or video applies to this native window. To replay the exact example, run `python3 /var/tmp/docket-8xg.1-pause/capture.py after /var/tmp/docket-8xg.1-pause/docket-after`. The script seeds a disposable Git checkout and closes its private window when it finishes.

## Final gates

All three commands passed in order at `9578e17b22cf682e4fc97119d7db35c7a82d4fe3`. `closeout.py gate` ran from the main checkout in `t108g` and exited 0: `gates feat/docket-8xg.1-pause: ok`. Receipt: `~/dev/utils/docket/builds/docket-8xg.1/gates.json`. Full workspace gate: 497 seconds, including 461 seconds of tests.

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-slots/verify-slots.sh
timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-collisions/verify-collisions.sh
```

The receipt reads tracking tip `474c86be` (#653, merged while this round ran). The branch and capture merge base remains `c2415b87` (#655). This worktree is clean. Publication and rollout remain with the coordinator.
