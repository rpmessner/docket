# Backlog by epic: Epics first, with fold and a restore Undo

## Summary

The Backlog tab now groups by epic. Each epic, and a **No epic** group, gets one heading with its count and **Hide tickets** / **Show tickets** beside it. Each row says **New**, **Kept** or **Parked with epic**. **Bring back epic** sits on the heading of an epic that is itself parked, and stays visible when folded. After it, an Undo receipt sits above the remaining groups.

```
Backlog
├─ [receipt] Brought back Harbor departures and 3 tickets.   [Undo]   (after a restore)
├─ Epic heading   title · count · [Hide tickets]            [Bring back epic]  (parked epics only)
│    New rows first, then Kept / Parked with epic; row actions stay on tickets
└─ No epic heading · count · [Hide tickets]
```

Tickets: docket-1ph.14
Design: docket-1ph.14 docket-q-d350ca2acf769d9d 0a079ea21ae69ad8736a205ef965234e4a920ee7e45691b3e0d88d4090aec80a Epics first
Visual change: docket-1ph.14/expanded: one heading per epic and a No epic group, counts, status on each row
Visual change: docket-1ph.14/folded: Show tickets hides a group's rows; the count and Bring back epic stay
Visual change: docket-1ph.14/brought-back: Undo receipt above the remaining groups after Bring back epic

Differences from the mockup at 074ec915 (where ys4's merged card differs, or the real build needed more):

- The heading's note under a parked epic is ys4's text ("Restores approval for the epic and its N parked tickets." or "Brings the epic back without approving it."), not the mockup's hand-written line. It counts the members the restore will move, not the rows shown.
- ys4's "N tickets parked with this epic" caption and its Epic pill are gone; the heading count says it.
- An epic that is in Backlog but was never parked leads its own group, with its own row first. It has no group action.
- Bring back epic no longer opens the Dashboard; the owner stays on Backlog to see the receipt. This is the one change to ys4's navigation. The cascade, what is written and what is skipped are unchanged.
- The parent-title line on a kept child row is gone: the heading says it. Its copy-number control went with it.
- The restore Undo is new in core. It is a receipt from the restore itself, not a rescan by parent (see Review notes, Risk).

## Try it

No preview server: the app is a native window, checked in a private headless Sway with the made-up fixture from the design pack. To try it yourself: `cargo run -p docket-cli -- ui` in a repo with a parked epic, then open **Backlog**. You should see:

1. One heading per epic and a **No epic** heading, each with a count and **Hide tickets**.
2. **Hide tickets** on the parked epic folds its rows; the button reads **Show tickets**, the count stays, and **Bring back epic** stays.
3. **Bring back epic** restores the group. You stay on Backlog; a receipt "Brought back … and N tickets." with **Undo** sits above the remaining groups. **Undo** parks the same group again. If any restored ticket changed since, Undo says "Couldn’t undo. This epic changed after you brought it back." and changes nothing.

## Evidence

Pictures: `~/dev/utils/docket/builds/docket-1ph.14/evidence/`, `manifest.json` lists every pair. Before is cached `origin/main` (a separate worktree under `/var/tmp`, built and removed afterwards), after is this head, both in private headless Sway at 1198 dark (primary) and 658 light (`extra`), cropped to the Backlog pane. The fixture is the design pack's made-up Harbor data. The after frames use the keyboard (Tab, Enter) because the headless seat has no pointer: the focus ring on **Show tickets** in the folded frames is real keyboard focus. Before-folded equals before-expanded, as the flat list has no fold. Before-brought-back reaches the same dataset with today's per-ticket actions.

Captured: f179e051ec5ff2d460e494a42701ed79dba302c4 afbbc5875fae31317ba8a5677cd4e3049aecf03d

| Change | Before (1198 dark) | After (1198 dark) |
| --- | --- | --- |
| docket-1ph.14/expanded | `before-expanded-1198.png` | `after-expanded-1198.png` |
| docket-1ph.14/folded | `before-folded-1198.png` | `after-folded-1198.png` |
| docket-1ph.14/brought-back | `before-brought-back-1198.png` | `after-brought-back-1198.png` |

Under each change in `manifest.json`, `extra` is the two 658 light pictures: before, then after (`before-<change>-658.png`, `after-<change>-658.png`). Round 3 retook all six pictures after merging main (`f179e051`, PR #592): before is a separate build of `f179e051`, removed afterwards; after is the merged head. The files are on disk; they are not published to a pinned URL.

Tests (new unless noted):

- `docket-core` `tests/go.rs`: `bring_back_epic_undo_parks_the_same_group_and_refuses_a_stale_receipt`.
- `docket-window` `input_tests/backlog_groups.rs`: one heading and count per epic plus No epic with New/Kept/Parked-with-epic per row, at 1198 and 658; Hide/Show folds one group and keeps Bring back epic; Bring back epic leaves the Undo above the remaining groups and Undo restores the group; a stale Undo changes nothing and says so; a child whose epic is not in Backlog has row controls only. `grouped.rs` also checks an unparked epic has no Bring back epic.
- `epic_park.rs` table test now covers the new `ReparkGroup` effect.
- Updated for the new layout: `backlog_epic_card_brings_back_only_unchanged_members` (stays on Backlog), `grouped_counts`, `grouped_actions`, `backlog_dates_only_when_recorded`, `unreachable` and `step_checkbox` (one more tab stop, the fold button), `parent_numbers_use_the_epic_not_the_child` and `row_reflow` (no parent line on Backlog rows), `quiet_close_aligns_standalone_and_epic_child_rows` (taller window).

Round 3: merged cached `origin/main` (`f179e051`, contains "Merge pull request #592") cleanly with `git merge --no-ff`; `cargo test -p docket-window --lib` on the merged head: 1174 passed, 0 failed. The final gate, run once from the main checkout through `closeout.py`, passed at merged HEAD `afbbc5875fae31317ba8a5677cd4e3049aecf03d`:

```
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.14 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output ends `gates feat/docket-1ph.14-backlog-epics: ok`. The gate command above is the single listed gate; closeout recorded it at that HEAD, so I did not repeat it with the second recording form.

## Merge Danger

**Door:** two-way for the window layout; one-way only in that core gains a public `EpicRestoreReceipt` and `EpicRestore.receipt` (additive, skipped from the CLI's JSON).

Bring back epic no longer navigates to the Dashboard.

**Blast Radius:** Backlog tab; one new core undo that writes ticket files and the park record.

## Review notes

**Standards.** Followed the house rules: the new restore state is in the existing `docket_fsm::machine!` table (`BroughtBack`, `Reparking`, `ReparkGroup`), not new booleans; folding is one set of (checkout, epic) keys, a bool per group, so no machine. Grouping is a pure `plan` function separate from rendering. Clippy with deny-warnings is clean after fixing a wildcard match, a subtraction and a shadow name. Open nits: the fold set lives in `backlog::Panel`, so it resets with the window; fine for now.

**Spec.** Every part of the goal holds: one heading and count per epic and No epic; Hide/Show; New/Kept per row; Bring back epic only on a parked epic and visible when folded; Undo above the remaining groups; row actions on tickets; a child of an epic outside Backlog shows under it with ticket controls only; unparented rows behave as before. Deviations are listed under Summary. "Parked with epic" stays as a row status, as in the picked mockup, rather than folding it into Kept; the goal text says New or Kept.

**Risk (persistence, concurrency).** The restore Undo is new core code. It uses the exact files the restore wrote (their text, path and the epic's own approval mark), not the shown list or a parent scan. Undo refuses if: a park record exists again, any written ticket differs from what the restore wrote, the epic's approval changed, another ticket's approval source would change, or tickets changed between the check and the write. It writes the record first and rolls back on any failure. Tested: round trip restores the original bytes and removes the approval mark; a second use of the same receipt is refused; an edit after the restore is refused and left alone. Not tested: partial restores (skipped members) through Undo and concurrent writers beyond the snapshot check. A later Bring back epic on another epic replaces the earlier receipt, so only the latest restore can be undone.

**Not verified or not built.** Keyboard focus return after a restore or Undo (the design pack asks for it) is not implemented. In a fresh window the first Tab lands on the first fold button, as the test and pictures show; I did not check screen-reader labels (the buttons carry "Hide tickets in <epic>" and aria-expanded). Light-theme badge and focus-ring contrast were looked at in the 658 pictures, not measured. The made-up fixture has no very long titles in the headings.

**Discovered work.** The headless-Sway capture needs a held virtual keyboard because the seat has none; a note for the capture tooling. No tickets filed.

Commits on `feat/docket-1ph.14-backlog-epics` over `4fc30a0a` (then the merge of main, `afbbc587`): undo receipt in core; Backlog by epic; border fix; test assertion; clippy fixes. No child agents ran. The test-session model was not needed. Command terminals `t7yc` and `t7yd` have exited. Both before worktrees under `/var/tmp` are removed. Terminal `t7yj` (round 3 gate) has exited.
