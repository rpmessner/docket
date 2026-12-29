# Epic parking: round 6 merge, recapture, gate

Captured: d410f7c37eef79757698c2b721cc548ee17edde9 05d93fdf93a188fcdacae658a178bdef79353c62

Visual change: docket-ys4/action — Move to Backlog on the epic's Board row.

Visual change: docket-ys4/confirmation — Inline review shows 7 tickets moving, 1 staying approved, and 2 builds that are not stopped.

Visual change: docket-ys4/undo — The Board receipt offers Undo after parking the group.

Visual change: docket-ys4/bring-back — Backlog shows a single card with Bring back epic.

## What changed

Merged cached `origin/main` (`d410f7c3`) into the branch as `05d93fdf`. Two textual conflicts, both resolved by keeping both sides:
- `crates/docket-core/src/lib.rs`: main's new `pub use provenance::{Provenance, SourceKind};` plus this branch's `EpicParkPreview/EpicRestore/ParkedEpic` re-export.
- `crates/docket-window/src/lib.rs`: model reload now calls main's `self.chats.configure(&model, cx)` (new signature) and the branch's `self.epic_park.prepare(&model, cx)`.

No other code changed this round.

## The two round 5 failures

On the merged head both pass (run together, `cargo test -p docket-window --lib`):
- `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content`: ok
- `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`: ok

I did not rerun them on a plain main checkout; the coordinator had already reproduced them on main (docket-p9m.25), and they did not fail on my branch after the merge. Neither test is touched by this branch.

## Evidence

Native captures in private headless Sway with the harbor fixture. Before is a separate build of an archive of `d410f7c3` (merged `origin/main`); After is a build of head `05d93fdf`. Pairs are 1198 dark above 658 light, cropped to the left pane. Files in `~/dev/utils/docket/builds/docket-ys4/evidence/`: `{action,confirmation,undo,bring-back}-{before,after}.png`, plus supplemental `action-1198-dark-after.png` and `action-658-light-after.png`. `manifest.json` is unchanged (four rows, same names). The capture script asserts on-disk state at both widths: Move, confirm, Undo, park again, Bring back epic all succeeded with the independent approvals kept. The two running builds are fixture statuses, not live processes. I checked the confirmation pair by eye: 7 move, 1 stays approved, 2 builds not stopped, second epic left alone.

## Differences from the picked pictures

Unchanged from round 5: both eligible Board rows show Move to Backlog (accepted in round 2); only the selected epic moves. No new difference.

## Review notes

- **Standards:** Merge resolution only; no new state or abstractions. No open findings.
- **Spec:** Window tests for counts, Escape/focus, stale Undo and partial restore passed in the full gate; native replay covers the four views and both restore paths. Epic lane Board, List, Graph and Timeline remain untouched and out of this slice.
- **Risk:** No change to persistence or receipts this round. Not exercised: a live build or a screen reader.

## Final gate

Command (run once from `~/dev/utils/docket` in terminal `t7xd`):

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ys4 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Result at HEAD `05d93fdf93a188fcdacae658a178bdef79353c62`: `check_gate docket-ys4: ok`, `gates feat/docket-ys4-park-epic: ok`. Log: `~/dev/utils/docket/builds/docket-ys4/gate-r6.log`. This is the recorded gate for the head; no commit followed it.

## Try it

Desktop app: select **Move to Backlog** on an epic's Board row, confirm, try **Undo**, park again, then open **Backlog** and use **Bring back epic**. Replay: `python3 .pi/ys4/capture.py .pi/ys4/r6-after .pi/ys4/r6-after-raw` from the worktree. No web preview, database, walkthrough JSON or video applies. Terminal `t7xd` has exited; no other terminals or Sway sessions remain.
