# Epic parking: round 5 merge repair

Captured: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 6319ca6e69643f2bdc252dd77e0b02a6e4f537b0

Visual change: docket-ys4/action — Move to Backlog on the epic’s Board row.

Visual change: docket-ys4/confirmation — Inline review shows 7 tickets moving, 1 staying approved, and 2 builds that are not stopped.

Visual change: docket-ys4/undo — The Board receipt offers Undo after parking the group.

Visual change: docket-ys4/bring-back — Backlog shows a single card with Bring back epic.

## What changed

Merged main at `7a422b75` into PR 556’s `11b8556a` and committed `6319ca6e69643f2bdc252dd77e0b02a6e4f537b0`. The only conflict was in `crates/docket-window/src/lib.rs`: model reload now calls both main’s `self.chats.configure(&model)` and the feature’s `self.epic_park.prepare(&model, cx)` before publishing the model. The topic’s added and removed code lines are identical against the new main. `git diff --check 7a422b75...HEAD` passed, the worktree was clean, and `docket check` returned no errors. No push.

## Evidence

Recaptured both revisions in private headless Sway with the harbor fixture, 1198 px dark above 658 px light, cropped to the left pane. The Before binary was built from an archive of the exact main SHA; the After binary came from the merged-head gate build. At both widths the native After replay clicked Move, confirmed, Undid, parked again, and used Bring back epic. Disk assertions found exactly eight parked records, kept both independent approvals, and verified an empty Backlog after each restore. The two running builds are fixture statuses, not live processes.

The old isolated fixture exposed the upstream issue-chat availability banner (docket-1ph.15). The replay now seeds `launcher.json` in its temporary home with a matching scratch `coordinator-start` declaration, modeling what sk-xr6.73 installs. This keeps the unrelated banner out of the captures; neither product code nor real user config changed for this adjustment.

Refreshed the eight images in `builds/docket-ys4/evidence/manifest.json` and the two supplemental action crops. Verified all ten copies byte for byte. The manifest keys and filenames are unchanged.

## Differences from the picked pictures

Both eligible Board rows show Move to Backlog, the same difference accepted in round 2; only the selected epic moves. Compared with the accepted round 4 captures, the only changed After pixels are in the animated Building glyphs: 97 in action, 101 in confirmation, and 198 in Undo. Bring back is pixel-identical. No new design difference.

## Review notes

- **Standards:** No new state, transition, suppression, or shared configuration. The two reload calls update separate shell fields from the same incoming model. No open findings in the resolution.
- **Spec:** Native replay verifies the four Board/Backlog views and both successful restore paths. The merged-head window tests for counts, keyboard Escape and focus, stale Undo, and partial restore all passed. The epic lane Board, List, Graph, and Timeline remain outside this slice.
- **Risk:** No topic change to persistence or receipts. The native replay verified the exact stored group (including independent approval isolation); the core and CLI tests passed for stale and superseded Undo, named skips, and unchanged single-ticket bring-back. No live build or screen-reader was exercised.

## Final gate

From `~/dev/utils/docket`, the only recorded gate command for this round was run in `t7c9`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ys4 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Tested HEAD: `6319ca6e69643f2bdc252dd77e0b02a6e4f537b0`. `check_gate`, fmt, and Clippy passed. Workspace tests reached the window suite (1,108 passed, 2 failed); the gate stopped with test status 101, wrapper exit 1. Its only failures were the two the coordinator had reproduced on main:

- `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content`
- `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`

Log: `~/dev/utils/docket/builds/docket-ys4/gate-fail-3.log`. No green gate receipt; checks after workspace tests did not run. Neither test was touched. Remaining: docket-p9m.25 owns those failures; rerun the full gate when its fix is on the target tip.

## Try it

In the desktop app, select **Move to Backlog** on an epic’s Board row, review the counts and confirm, then try **Undo**. Park it again and open **Backlog** to try **Bring back epic**. Private replay from the build worktree: `python3 .pi/ys4/capture.py .pi/ys4/r5-after .pi/ys4/r5-replay`. No web preview, database, walkthrough JSON, or video applies. All command terminals (`t7c9`, `t7db`, `t7dd`, `t7dg`, `t7dh`, `t7dk`) exited. No child agents or private Sway windows from this run remain.
