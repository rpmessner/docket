## Summary

Tickets: docket-xg4.44
Design: docket-xg4.44 docket-q-85f4b9d161b0237b b2097853307cf50cb6be6b58021942452022111caeb872253d4c34566d6e134b Coordinator handoff shelf
Visual change: docket-xg4.44/board-1198-dark: the Board's Stalled lane holds only builds that escaped the process, each with its reason; tickets waiting for review or publish move to a "Coordinator handoff" shelf below the lanes; an unreadable hold is Blocked with a "Hold unreadable" warning (1198 dark).
Visual change: docket-xg4.44/list-1198-dark: the List's Stalled filter and the footer chip show the same tickets as the Board lane, with the reason on each row.
Visual change: docket-xg4.44/board-658-light: the same lanes and shelf at 658 light.
Visual change: docket-xg4.44/list-658-light: the same rows and chip at 658 light.

"Stalled" now means one thing in the window: a build that escaped the usual process and needs someone to look. The Board, the List and the footer chip had three different rules and three different numbers.

```diff
 fixture: 13 claimed tickets
-Board Stalled lane: 10      List Stalled filter: 11      footer chip: 10 (from the Go ledger)
+Board, List and chip: the same 4
+  Attention in Herdr | No build running | Usage limit reached | Gate not responding
+Coordinator handoff shelf (Board, below the lanes): 6
+  Waiting for review (4), Waiting to publish (2)
+Blocked: a hold or question docket cannot read, with "Hold unreadable" / the question's warning
 Building: unchanged
```

One reading of the pick was made by the coordinator and is the owner's to overrule: a claimed ticket with no build is **not** Stalled while the scheduler has it in the slot line or holds a live grant for it, whatever the job kind. A prepared build waiting an hour for its slot is inside the process. It is Stalled ("No build running") only when it is out of the line with no live grant, for example started and then freed with no terminal. The scheduler's actual waiting and granted lists decide this, not the capacity estimate.

This replaces the count in pull request 479 (docket-xg4.37.2) and covers the hold and question mismatch of docket-xg4.41. The rule is written into `docs/specs/status-vocabulary.md`. No lint exceptions, no protected files.

## Try it

After this is installed: the footer's "N stalled" button, the Board's Stalled lane and the List's Stalled filter show the same tickets. Reviewed builds waiting for your Approve or for publish are on the Coordinator handoff shelf at the bottom of the Board, not in Stalled.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 0dba43e465c07d49bb6854c12534d07f58c0b47f

- **Before:** `only_the_four_escaped_builds` returns no tickets; the window tests fail on the missing shelf, the missing reason and the unreadable hold in the wrong List state.
  **After:** 16 focused tests pass, including an unreadable question and two replays through the real slot reader: prepared and waiting is not Stalled; started, freed and absent is.
- Both widths, same fixture before and after: Board ten and List eleven become four and four; the chip reads 10, then 4.
- The extra picture is a crowded Board (28 stalled): the shelf starts below the fold and ordinary scrolling reaches all six handoffs.
- Pictures are native captures of a made-up repository with a fake Herdr in a private headless session, cropped to the main pane and the footer chip.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at 0dba43e4 on base ebdd0dab.

Differs from the approved pictures: the fixture's tickets carry Go marks, so cards show their green approval checks (the real old chip counts from the Go ledger and does not appear without them); the chip has the button styling from pull request 496.

Not verified: macOS; colour-vision simulation. Outside this change and still on their own rules: CLI diagnostics, the Work approvals "Stuck" ledger, remote machine summaries, Graph and Timeline.

## Merge Danger

**Door:** two-way

**Blast Radius:** board-and-list

Every project's Board, List and footer count change at once, and the number will drop. One change outside the window crate: `crates/docket-core/src/herdr.rs` factors out the existing usage-limit screen scan so the window can show "Usage limit reached"; each refresh may read one screen per stopped claimed terminal, inside one shared three-second limit, off the paint path. When Herdr cannot be read the old display is kept.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
