# Review desk: Queue and item tabs

Visual change: `review-desk`, approved option **Queue and item tabs** in `docket-q-03f70380469eeb4e`.

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 61fe8d8996cd7d514b0d0556ae01b88a7103d3fb

## What changed

- A plain Review desk heading shows unread mail separately. The queue menu shows counts by queue, and History stays in the header.
- In split view, opening a row gives you two tabs: the queue and that item. Neither tab appears before you open an item. Choose another row to replace the item. Long item titles end in an ellipsis and show their full text on focus or hover.
- At narrow width, Tickets and Decisions remain the only tabs. Back returns focus to the selected row. Resume or the selected row reopens the reader without losing its draft.
- Results opens from a button above the queue and has a Back button. The existing readers still own all writes and actions. The only product change outside the Review desk modules is the routing in `crates/docket-window/src/view/panes.rs::decision_body`.

## Evidence

[Manifest](evidence/manifest.json) lists [Before](evidence/queue-item-review-desk-before.png), [After](evidence/queue-item-review-desk-after.png), and eight full-window After PNGs. Each sheet is 2424×1620. Queue, Question, Pull request, and Results run left to right. The top row shows the 407 px sidebar of the 1198 px dark window. The bottom row shows the 644 px interior of the 658 px light window. Both runs used the design round's fictional Git repositories and fake forge replies, with native GPUI offscreen capture inside private headless Sway. The owner's window was not used.

The first Before run used `9d4e3cab`. Its image was not pixel-identical to `ebdd0dab`, which also contains the new footer. The manifest uses fresh Before captures from an archive of `ebdd0dab` and fresh After captures at `61fe8d89`. Both native capture tests exited 0.

## Differences from the approved sheet

Compared with the pinned [option A sheet](https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/review-desk/queue-item-tabs.png?raw=true), the Queue and Pull request tiles match pixel for pixel within the desk at both widths. The remaining desk differences are the generated question IDs (1,250 dark and 979 light pixels) and the Results finish times (292 dark and 213 light pixels). All four light tiles also show the already-merged #496 footer outside the desk, with 7,027 differing pixels per tile. No other differences appeared in the comparison.

The rendered review found no change needed to the heading hierarchy, alignment, typography, or action rails. Queue metadata sits below the title in the measured sidebar and beside it in the light window. The tab underline and selected row mark position; the labelled Results button and Back make the separate page clear. Left and Right switch between the two split tabs, following the usual tab convention. Screen readers and forced-color modes were not checked.

## Verification

- **Red:** on `9d4e3cab`, `split_review_desk_has_tabs_only_when_there_is_an_open_item` failed on the unwanted `tab Needs you 7`. The baseline captures in that run passed.
- **Green:** warning-denied `cargo clippy -p docket-window --all-targets --all-features --locked --offline` passed. The focused Review desk, Results, and affected input tests passed 34/34 before the two base merges. They exercise mouse and keyboard routing, selecting another item, title reveal on keyboard focus and hover, per-queue counts, History, Results comments, draft survival across resize, successful save, and a stale save that refuses the write and preserves the draft.
- `docket check` in the main checkout returned `valid: true`, no errors, and 23 existing warnings. `git diff --check ebdd0dab...HEAD` passed; the build worktree is clean.
- The implementation commit is `f66ebccef5f9e44f316cbfbb51b418d3f41797d8`. The two base merges are `00f9fc73` and `61fe8d89`. The first gate on `00f9fc73` was stopped at the coordinator's request when #497 landed. It is not the passing gate.

Final gate invocation and sole recorded command, in order:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.9 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t5r8` exited 0 at `61fe8d8996cd7d514b0d0556ae01b88a7103d3fb`. [The gate receipt](gates.json) records the same head, base, and command:

```text
check_gate docket-1ph.9: ok
gates feat/docket-1ph.9-desk-expand: ok
```

## Review notes

### Standards

Reviewed the three-dot diff against the brief's initial `9b282791` base and isolated the feature against `ebdd0dab` after the prescribed merges. The Review desk's `docket_fsm` table declares the queue, reader, and inspect transitions; the adapter applies effects. The narrow and split controls are separate. Fixed the Clippy findings without lint exceptions. No Critical or Important findings remain. The unrelated imported changes were not re-reviewed.

### Spec

Reviewed against `docket-1ph.9` and the coordinator's replacement of Expand in place with the owner's option A. Fixed a narrow Back bug found by input replay: the old focus handle disappeared during repaint, so Return did not reopen the row. Back and the row now share a focus handle. All eight captures match the layout, with the pixel differences listed above. No Critical or Important findings remain. The parked badge-count and pull-card-spacing changes were left alone.

### Risk

The important boundary is that switching the visible desk pane must not submit or change the target of a write. Native input replay against scratch repositories verifies that a draft saves to the expected question after queue switching and resize, and that a concurrent answer refuses the stale save without losing the draft. Existing tests exercise approval of the current PR head and saving Results comments. No persistence format, wire format, or approval policy changed. Live GitHub and Herdr delivery were outside the fixture check. No known implementation work remains for this round. Publication and install belong to the coordinator.

## Try it

There is no browser preview unit, URL, database, walkthrough JSON, or video for this native app. To replay the fictional capture on this machine without touching the review evidence, run from `~/dev/utils/docket-1ph.9-desk-expand`:

```sh
DOCKET_NEEDS_YOU_SHOTS="$(mktemp -d)" bash .pi/sidebar-capture.sh after native_sidebar_pictures
```

The command prints the output folder, seeds its own fixtures, and closes private Sway. In the installed build, open a question at 1198 px and use Left and Right to switch between it and the queue. Type a draft, narrow the window to 658 px, then use Back and Resume. You should see your original draft and only the Tickets and Decisions tabs.

No test agents or live previews were opened. All command terminals exited: `t5mm`, `t5mv`, `t5n8`, `t5n9`, `t5nb`, `t5ng`, `t5nw`, `t5ny`, `t5p1`, `t5p3`, `t5p6`, `t5p8`, `t5pc`, `t5pg`, `t5pp`, `t5pr`, `t5r5`, `t5r7`, `t5r8`. No scratch Docket window or compositor remains.
