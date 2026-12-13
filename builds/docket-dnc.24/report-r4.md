# docket-dnc.24 — Timeline triage

Ready for coordinator integration on `feat/docket-dnc.24-timeline-triage` (base `3bc29d43e891c1fe5297b53c081a5a169d148385`). Clean worktree; no push, PR, merge or real ticket edit.

- `b7c707b8513c828c1bfda0cafd44de90838c4b1a` — shared locked writer, receipts, CLI, spec
- `fbe926e43b060ec2daa2703483610e7c7fd2265a` — preserve unknown idle days except for owner reaffirmations, ordering test and CLI help
- `01456e101212413ad10a4ee5330349ae7005dda6` — Timeline controls, keyboard, receipts, Undo, notices and rendered tests

`Status::Deferred` already exists. Defer uses the existing transition and a dated `owner: deferred` note, not a label. Deferred rows sort last and are muted. Still wanted adds `owner: still wanted` and immediately resets Timeline and `triage --list` effective idleness, even before commit. Close checks nonclosed children and fresh `hc` live ticket labels; as agreed with t1, unavailable Herdr falls back to `in_progress` as building. Window writes including Undo each send one `[docket] triage: <id> <action>` via Wake to the checkout coordinator or global fallback. CLI writes send none. Actions use `still-wanted`, `defer`, `close-stale`, `undo`.

## Decision 34 (`docs/specs/docket.md`)

34. (owner, question docket-q-a5a6dd151d31c9d0) On the Timeline, the owner may make three ticket edits: Still wanted adds a dated owner note, Defer sets deferred status and adds a dated owner note, and Close as stale closes with reason `stale` after confirmation. Open children or a live build prevent closure. These decisions belong in the ticket history, not live steering. Like answers, they stay uncommitted until the coordinator includes them in a pull request. While the window is open, Undo can restore the previous ticket bytes only if the saved content still matches. Undo does not grant Go.

## Row machine

`crates/docket-window/src/timeline/triage.rs` uses `docket_fsm::machine!`. All unlisted pairs refuse; effects run outside the pure step.

| State | Event | Next / effect |
|---|---|---|
| Idle | Keep / Defer | Writing / Note or Postpone |
| Idle | Close | Confirming |
| Confirming | Close | Writing / Finish |
| Confirming or Failed | Cancel | Idle |
| Done or Failed with receipt | Undo | Writing / Restore |
| Writing | Saved | Done with receipt |
| Writing | Restored | Idle |
| Writing | Error | Failed with reason |

## Verification

- Red before implementation: CLI owner assertion failed and the pointer test opened TimelineReading instead of acting. Green: `cargo test -p docket-cli --test write triage` (3) and `cargo test -p docket-window triage` (4). Coverage includes owner refusal, JSON, note and status changes, deferred order, exact-byte Undo of noncanonical text, refusal after later edits, table safety, Tab/Enter, rendered clicks for all actions and Undo after reload, two-click close, parent and live/offline build refusals, and exactly six notices for three edits and their reversals via isolated recording hc.
- `docket check` valid, `git diff 3bc29d43...HEAD --check` clean. `scripts/gate.sh` exit 0 (t8p; `/tmp/docket-triage-gate.log`). Earlier passes exposed unknown-idle regression, lint/test issues and text guard matching a doc comment; corrected before final run. No protected changes.

```text
117 passed; 0 failed (window)
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (240 tests, 0 expectations)
Ran 10 tests in 0.271s
OK
```

- Silent Hyprland workspace 15: isolated scratch runtime `/tmp/triage-ui.jWjGck/run`, config/state, one scratch checkout, no coordinator and PATH without hc. PID 2865380 showed Timeline → selected test-1; `ui shot` captured the selected row and drawer. Closed that process only after matching its runtime. Final Hyprland client check: no scratch PID or matching runtime remains.
- Captures in `builds/docket-dnc.24/evidence/`: `triage-workspace.png` (live window), `triage-initial.png`, `triage-buttons.png`, `triage-confirming.png`, `triage-refusal.png`, `triage-still-wanted.png`, `triage-defer.png`, `triage-close-stale.png`, `triage-narrow.png` (rendered GPUI test windows, narrow 520 logical px). Affordance review caught buttons showing on all rows and obscuring Idle/Age at wide width. Fixed both and inspected the new captures. At narrow width the controls temporarily cover the right side of the track without wrapping.

## Standards

Reviewed against base, AGENTS.md and the house baseline. No outstanding violations found. State transitions and refusals are explicit; core owns record operations and has no UI dependency.

## Spec

No missing triage-line requirements found. Try the built `target/debug/docket triage --list` for the JSON queue. In a scratch window hover a Timeline row or Tab to it; Close as stale should change to Confirm close without editing. Confirm on a leaf and Undo even after the watcher reloads. The closed receipt stays in its former slot. CLI edits require `docket triage <id> still-wanted|defer|close-stale --owner`.

## Risk

The second window write path uses the same worktree/common-store locks, validated snapshot, atomic publish and recheck as other ticket writes. Undo compares the exact postimage under lock. Proof level 4: `triage_undo_preserves_noncanonical_bytes_and_refuses_later_edits ... ok`; `input_tests::wake::triage ... ok`. Closing revokes direct Go as usual; Undo restores only the tracked file. As with existing writes, noncooperating external editors are not locked. No open blocking findings. Not judged: split-desk integration (separate branch). Recheck pane width after merging PR 67: the overlay currently uses window width and drawer presence in `timeline/triage.rs`; use the new pane width there and in `timeline/view.rs`. Shell wiring is limited to initialization, preparation, reload guard, snapshot and Wake matching.
