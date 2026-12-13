# docket-dnc.37.7 — Graph batch go

Branch `feat/docket-dnc.37.7-mark-all-go`, clean in `docket-allgo`. No push, PR, merge or ticket changes.

- `a21e942848b79e69a4c6e30fb3cbd0558416e9ba` — staged owner batch and timestamp-bound Undo.
- `697d4c1428869b99018b85ba0d6c8ab81b9ee19a` — Graph actions, preview, receipt, stale reload guard and rendered interaction tests.
- `b326f55a8175b3048f3b78c58381f0c09f23c25d` — receipt transitions, next-attempt dismissal and timeout tests.

## Try it

In a scratch checkout configured for `target/debug/docket ui`, open Graph. “This epic” covers the current page. “All epics” covers the union of Graph pages in this checkout, excluding Board-only tickets. Hover or Tab shows the IDs (including off-page ones) and highlights current targets. Click or press Enter to mark; the nodes show Go. Undo lasts eight seconds or until the next action. Zero-count actions disappear; the redundant all-epics button is omitted for one epic. Lock errors appear beside the controls. No CLI extension: selection depends on Graph membership and the window's live-build snapshot, unlike CLI ready.

## Evidence

`evidence/{before,per-epic,hover,receipt,undo,failure}.png` from a made-up orchard repo on workspace 15 silent. Used temporary scratch-only GPUI pointer injection for the unfocused window and `ui shot`; removed the probe and rebuilt the normal CLI. Verified four new owner marks on disk, then only the original mark after Undo. Captures precede the final receipt lifecycle fix (no visual changes). Scratch PID 4111021 closed; verified remaining docket runtimes were not mine. No real coordinator used for tests.

Red → green: `tests::batch_go` covers owner refusal, readiness including live builds and inherited marks, read-only second file with no partial save, exact Undo and refusal of a superseded receipt. `input_tests::wake::graph_batch` covers rendered labels, Tab/Enter, busy checkout, both scopes, exact one `send --json --if working t99 [docket] ready: test-1.1 test-2.1` across two reloads, Undo, failed next action and expiry. The old graph badge test broke on its fixed pixel; now it uses the rendered badge. `graph::batch::tests::only_an_offered_receipt_allows_clearing` exercises TABLE.

`scripts/gate.sh` exit 0, 112 window tests passed. `docket check` valid, zero errors. `git diff 98bb7a8...HEAD --check` clean. Gate tail:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (232 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.258s

OK
```

## Review against 98bb7a8b724b9c0bea0a200cbb9b013a65b1e43d

**Standards:** Added a receipt machine after review and verified all pairs. No protected changes. Shared merge points: `view.rs` Graph setup, `control.rs` dismissal, `lib.rs` reload guard, `input_tests.rs` hitboxes. Affordance: controls, count, highlight, status and inline failure visible in captures. Minor: preview text adds a line and shifts the centered diagram slightly.

**Spec:** Uses `ready`, `go_source` and `Ticket::set_go`; no epic mark is created. Existing epic approval still covers future descendants. Blocked work stays out. To support advance approval, introduce a distinct opt-in selection/preview of blocked open tasks and revalidate that policy on write; individual marks already persist while blocked and enter the wake queue only once ready. No schema change needed.

**Risk:** `repository/write/batch.rs` stages and syncs all replacements, retains original inodes via hard links, rechecks sources and rolls back earlier renames on publication error under one checkout lock. This is not crash-atomic across files: an unrelated lock-free reader could see intermediate renames, a process crash could interrupt publication, and an independent rollback failure leaves a reported recovery directory. Late rename/rollback failure was not fault-injected. Filesystems without hard links refuse safely before publication. The initiating window retries snapshots started before its write finished; normal reload sends the existing batched wake. Undo cannot recall a wake already delivered. Live-build exclusion uses the latest window poll, not a reservation.

**Verdict:** Ready for coordinator review under the existing checkout-lock model; if crash-atomic visibility is required, that needs a stronger storage protocol. No other behavior set aside beyond optional CLI and advance marks.
