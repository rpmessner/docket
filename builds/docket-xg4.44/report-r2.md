# docket-xg4.44 — Stalled and coordinator handoff

Commit `0dba43e465c07d49bb6854c12534d07f58c0b47f` on `feat/docket-xg4.44-stalled-rule`. Clean worktree; not pushed.

## What changed

The local Board, List and footer use one display rule. The Board puts review and publish handoffs on their own shelf below the lanes. An unreadable hold or question is Blocked on both Board and List, with the specific warning. The footer keeps the already-merged button and counts only the same Stalled tickets. The status vocabulary spec records the rule.

Visual change: docket-xg4.44/board-1198-dark: Four Stalled cards, two Building cards, six coordinator handoffs and the unreadable hold in Blocked.
Visual change: docket-xg4.44/list-1198-dark: The Stalled filter and chip agree on the four tickets and show their reasons.
Visual change: docket-xg4.44/board-658-light: The same lanes and shelf at narrow width; the extra image shows the shelf after scrolling a crowded Board.
Visual change: docket-xg4.44/list-658-light: The same four rows and chip at narrow width.

The count replaces docket-xg4.37.2's held PR 479; no counting work remains there. The existing footer styling and navigation came from docket-xg4.29. The hold and question mismatch in docket-xg4.41 is covered, with no known work left on that mismatch.

## Coordinator’s slot interpretation and fixture change

A prepared claim with no terminal is still in the normal process while the scheduler lists it in the slot line or holds a live grant for it, regardless of job kind. A capacity estimate is not evidence of either. The first Go-marked native run gave Harbor-02 a New grant, so that run correctly counted three. The coordinator confirmed this distinction. The final fixture records Harbor-02 as Started then Freed, with no terminal and no place in the line. A window test replays each side through the real slot reader: prepared and waiting is not Stalled; started, freed and absent is Stalled.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 0dba43e465c07d49bb6854c12534d07f58c0b47f

- Manifest: `~/dev/utils/docket/builds/docket-xg4.44/evidence/manifest.json`. Private headless Sway, fake Herdr, scratch ticket repo and history. The captures use the native main pane and native footer chip, with the right pane excluded. The script clicked the real chip to open the filtered List. All recorded fixture PIDs exited; no owner window was used.
- Both widths: **Before** Board `harbor-01`–`10`, List `01`–`10` plus `13`, chip 10. **After** Board and List `01`–`04`, chip 4. The shelf has `05`–`08` Waiting for review and `09`–`10` Waiting to publish. `11` and `12` remain Building. The crop check verified these memberships and counts.
- The crowded extra adds 24 escaped claims. The shelf starts below the fold, but the existing Board scroll reaches all six cards while the footer still reads 28. No new fixed shelf or scroll control.
- Test-first: `cargo test --workspace --locked only_the_four_escaped_builds` first returned `[]` instead of the four IDs; the focused pure test then passed. `cargo test -p docket-window --locked --lib input_tests::stalled_display` first failed on the missing shelf, missing reason and unreadable hold in the wrong List state. After implementation, the focused run for `stalled_display display_state kit::footer ledger::stalled` passed 16/16, including the unreadable question case and the slot replays. `docket check` in the main checkout returned valid, no errors, with existing ticket warnings.

## Differences from the approved pictures

The design Before chip used a count borrowed from the Board, not the live chip. The real Go-marked baseline independently reads 10: it counts the ordinary handoffs as stalled and excludes the unreadable hold that the old List misclassifies. The owner-approved fixture now has Go marks on both sides, so the native cards also show their green approval checks. The chip has the independently merged footer button chrome; its ink was not changed here. The final narrow Board and List have the same shelf, labels, row membership and layout as the picked option.

Rendered critique: the shelf's shared border groups handoffs without asking the reader to scan a fourth lane (law of common region). The quiet shelf and warm Stalled marks preserve hierarchy; reasons remain legible without color. No clipped titles or handoff labels on the pictured fixture. Sampled native chip contrast is about 4.55:1 light and 6.12:1 dark. The shelf isn't initially visible on the crowded Board; the extra verifies that regular scrolling reaches it. No color-vision simulation or brand review.

## Review notes

- **Standards:** Reviewed against the brief's `9b282791` base, separating the instructed incoming merges; the owned diff is `ebdd0dab...HEAD`. The display rule is a read-only projection, not a lifecycle transition. Fixed the research-review placement that otherwise reassigned Board cards after the shared rule ran. Clippy passed with warnings denied; no lint exceptions or protected paths changed.
- **Spec:** Native capture caught the distinction between an absent claim and a claim in the scheduler's line. Confirmed the interpretation above and added input tests using real slot-history replay. Preserved legacy display when the live read is unavailable. CLI diagnostics, Work approvals' broader Stuck ledger, remote summaries, Graph, Timeline and reader are outside this slice. No unresolved Critical or Important findings.
- **Risk:** The one change outside `docket-window` is `crates/docket-core/src/herdr.rs`. It factors out the existing live usage-limit screen scan. Each window refresh can check the existing client once (up to one second on platforms with a preflight) and read at most one screen per unique stopped live claimed terminal within one shared three-second budget. No finished-history scan in the window; no changed CLI behavior, client selection, wire fields or record writes. The native usage-limit capture exercises that read path and the full workspace gate passed.

## Final gate

Passing HEAD: `0dba43e465c07d49bb6854c12534d07f58c0b47f`. Gate receipt: `~/dev/utils/docket/builds/docket-xg4.44/gates.json`.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.44 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Ordered gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

```text
check_gate docket-xg4.44: ok
gates feat/docket-xg4.44-stalled-rule: ok
```

The first call timed out at the default 1,800 seconds while still queued for a gate slot (`gate-fail-1.log`, known docket-nwi.38). The authorized retry with 3,300 seconds acquired a slot and exited 0 without overriding slot policy. Gate terminals: `t5rb`, `t5s8`. Other finished shell probes: `t5p9`, `t5pd`, `t5pm`, `t5ps`, `t5pt`, `t5q0`, `t5q1`, `t5qg`, `t5qj`, `t5qn`, `t5qt`, `t5qz`, `t5r0`, `t5r6`. No child agents or preview left running.

## Try it

Native app, no preview unit, URL, database, browser walkthrough or video. To reproduce before worktree retirement, run from `~/dev/utils/docket-xg4.44-stalled-rule`:

```sh
OMP_THREAD_LIMIT=1 nice -n 19 python3 .pi/capture-stalled.py target/debug/docket after 1198 658
```

The script seeds the scratch repo, starts private Sway, shoots the Board, clicks **4 stalled**, shoots the List, then exits. Expect four Stalled tickets and six handoffs on the Board, and the same four Stalled tickets in the List. Raw frames are under `.pi/stalled-frames/`; the cropped pictures linked by the manifest are the review artifact.
