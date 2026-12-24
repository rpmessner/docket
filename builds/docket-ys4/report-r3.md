# Epic parking: main merge and fresh captures

Captured: f8e364126ac4675e58befc9342632ba623d49a88 43f7fb9143414ef1ada8f6ef585f4e3891c90e0c

Visual change: docket-ys4/action — Move to Backlog on the epic’s Board row.

Visual change: docket-ys4/confirmation — Inline review shows 7 moving tickets, 1 staying approved, and 2 builds that will not be stopped.

Visual change: docket-ys4/undo — A Board receipt offers Undo after parking the group.

Visual change: docket-ys4/bring-back — Backlog shows one epic card with Bring back epic.

## What changed and what passed

Merged cached `origin/main` (`f8e36412`) into the build branch at `43f7fb9`. Git auto-merged the CLI catalog and both crate roots; there were no conflicts to resolve. A diff against the new base has the same added and removed lines as round 2. No product edits in this round; docket-1ph.14 and the epic lane Board, List, Graph, and Timeline remain out of scope.

- Focused tests at the merged head: 35 core `go` tests, 31 CLI `write` tests, and 38 window tests selected by `epic` passed. That includes the 7/1/2 counts, keyboard cancellation, exact group Undo, stale refusal, named skips on restore, and single-ticket bring-back.
- Rebuilt both revisions and retook all four native Sway pairs with the same harbor fixture, 1198 dark above 658 light. The new Before shots come from `f8e36412`, not the design round. Both After runs clicked Move, confirmed, Undid, parked again, and brought back the epic. Disk assertions checked the eight parked records and preserved the two independent approvals. The building tickets are fixture statuses, not live Herdr builds.
- Replaced all eight images listed by `evidence/manifest.json`, checked the crops exclude the Review desk, and updated `pr.md`’s `Captured:` and gate lines. `docket check` returned no errors, `git diff --check` passed, and the worktree is clean.

## Differs from the picked pictures

Both eligible rows show Move to Backlog because the picked mock only wired its button to Harbor departures. Only the epic you act on moves; Pier accessibility keeps its approval. This is the same difference accepted in round 2. The Backlog card still matches the pick.

![1198 px dark: both eligible rows](evidence/action-1198-dark-after.png)

![658 px light: both eligible rows](evidence/action-658-light-after.png)

## Review notes

- **Standards:** The exact round-2 topic edits carried over. No new lint, API, or state-machine changes and no open findings.
- **Spec:** The fresh captures and input tests confirm the same Board/Backlog behavior at the new base. No new visual differences.
- **Risk:** No new persistence or wire behavior. The merged-head tests still verify that stale or superseded receipts cannot reopen changed work, and that partial restore preserves and names changed members. No live-build or screen-reader check was added.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ys4 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```
check_gate docket-ys4: ok
gates feat/docket-ys4-park-epic: ok
```

`gates.json` records the single inner command, exit 0, base `f8e364126ac4675e58befc9342632ba623d49a88`, and tested head `43f7fb9143414ef1ada8f6ef585f4e3891c90e0c`. No rerun was needed. No remaining build work; publication is with the coordinator.

## Try it

In the installed desktop app, open Board with the epic rows showing. Move an epic to Backlog, confirm the counts, and try Undo. Park it again and choose Bring back epic from Backlog.

Private replay in the build worktree: `python3 .pi/ys4/capture.py .pi/ys4/r3-after .pi/ys4/r3-after-raw`. It seeds the made-up fixture, checks the saved tickets, and writes PNGs at both widths. No web preview unit, owner, URL, database, walkthrough JSON, or video applies. No scratch window or compositor remains. Command terminals `t6qr`, `t6r1`, and `t6r2` exited; no child agents ran.
