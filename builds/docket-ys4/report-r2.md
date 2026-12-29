# Park an epic from the Board

Captured: 55b1b39a69c76835d2183edd9acc6d1a406de80d a7e829bba80a361cddd58a945677786393a43817

Visual change: docket-ys4/action — **Move to Backlog** sits under each eligible epic’s name on its Board row.

Visual change: docket-ys4/confirmation — The inline panel names the epic and shows how many tickets move, stay approved, or have builds that are not stopped.

Visual change: docket-ys4/undo — The Board leaves a receipt with **Undo** and keeps separately approved work visible.

Visual change: docket-ys4/bring-back — Backlog groups the parked tickets into one epic card with **Bring back epic**.

## What changed

- The existing park cascade now saves its exact membership and before/after ticket snapshots in the checkout’s Git directory. Undo requires the current record and every parked ticket to match. Bring back restores eligible members and names the ones it skipped. The one-ticket `triage bring-back` is unchanged; `triage ID bring-back-epic --owner` is the group command.
- The window uses a declared state machine for review, saving, Undo, and restore. Escape cancels the confirmation and returns focus to the row action. A stale Undo changes nothing and directs the owner to Backlog.
- The epic’s own lane Board, List, Graph and Timeline still have no group park control. Parks made before this change have no group record and keep their existing Backlog presentation.

## Evidence

- `evidence/manifest.json` maps all four changes to paired crops: 1198 px dark above 658 px light, with no Review desk in frame. The eight Before crops match the design round’s pinned assets at `61cb10d2d1d56ac240168c8251d9eec64640f8a3` byte for byte before pairing. Those assets were captured at the brief’s base. The After crops are a fresh private Sway run of the final head.
- At both widths the Sway run clicked Move, confirmed, clicked Undo, parked again, and clicked Bring back epic. Disk checks after each action found the epic plus exactly seven parked children or an empty Backlog, as appropriate. The separately approved child and Pier accessibility kept their direct approvals. The two building tickets are fixture statuses, not live Herdr processes.
- Core and CLI tests cover full group Undo, an unseen approval change, stale and superseded receipts, partial restore with named skips for edited and closed members, independently parked work, and unchanged one-ticket bring-back. Window input tests cover 7/1/2 counts, Escape and Enter, stale Undo, and the named skip shown after bringing back a group. Core Undo, the new CLI command, and both new window entry points failed at their intended seams before implementation.

## Differs from the picked pictures

The real Board adds **Move to Backlog** to both eligible rows because the mock hard-coded its button to Harbor departures. Only the epic you act on moves; Pier accessibility keeps its approval. The coordinator confirmed this matches the picked design pack. The Backlog card has no difference.

![1198 px dark: both eligible rows](evidence/action-1198-dark-after.png)

![658 px light: both eligible rows](evidence/action-658-light-after.png)

## Review notes

- **Standards:** Fixed focus restoration after paint and preserved the existing three-example CLI help limit. The state table declares refusals as well as edits; its test proves only Confirm can park and only a live receipt can Undo. No open Critical or Important findings.
- **Spec:** The 7/1/2 review, Undo, stale refusal, and Backlog restore pass through real controls. The confirmation remains under its epic and the counts stay aligned at both widths. The repeated action is the only picture difference. The other views listed above were left out of scope.
- **Risk:** The safety check is the saved membership and exact parked snapshots rechecked under the shared writer lock, with a whole-checkout recheck before publishing a restore. The stale and superseded tests execute those checks and verify that an old receipt cannot restore a changed or newer group. Restore refuses if it would change approval for work outside the selected edits. The receipt field is optional for old receipts; ticket Markdown and the existing cascade stay compatible. No power-loss or screen-reader test was run.

## Gate and commits

| Commit | Slice |
| --- | --- |
| `076480a80101eadbc803cada35d7b68d34919d46` | Core park record, safe restore, CLI and tests |
| `a62a35acd30cfe13f6639d4859cfd8993fcc1917` | Board action, confirmation and Undo |
| `c75ac554878f04a3608b55a4957c3df389450c39` | Backlog card and group restore |
| `a7e829bba80a361cddd58a945677786393a43817` | Keep triage help within its three-example limit |

From the main checkout, the final gate was:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ys4 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```
check_gate docket-ys4: ok
gates feat/docket-ys4-park-epic: ok
```

`gates.json` records exit 0 for that single inner command at `a7e829bba80a361cddd58a945677786393a43817`. Its local tracking base was `6ee38e4a65850acb191ccfe78d667acd3f6b8841` after #504; the checkout was not rebased, and Before stays pinned to the brief’s `55b1b39a`. The first gate found the fourth help example (`gate-fail-1.log`), now fixed. The next spent 43m20s queued, then timed out in the existing linked-merge model without a failing assertion (`gate-fail-2.log`). I stopped the short retry I had started when the coordinator authorized the longer timeout because of load. `docket check` reports zero errors and `git diff --check` is clean.

## Try it

In the installed native window, open **Board** so the epic rows are showing. Choose **Move to Backlog** on an epic, check the counts, and confirm. The row disappears and **Undo** appears. Park it again, then open **Backlog** and choose **Bring back epic**. You should see the epic back on the Board, with any skipped tickets named.

Private replay from the build worktree: `python3 .pi/ys4/capture.py target/debug/docket .pi/ys4/raw-final`. It seeds the fictional harbor fixture, drives the real controls, and records PNGs; it passed at both widths. This is a desktop window, not a browser preview: no preview unit, owner, URL, database, walkthrough JSON, or video. Scratch windows and Sway processes were closed and their absence verified.

No remaining implementation work in this slice. Publication and integration are with the coordinator. No child agents ran. Last command terminals: `t619` (CLI help check and native build), `t5zc`/`t61b`/`t62p`/`t62q` (gate attempts), `t63n` (final captures); all exited.
