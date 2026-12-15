# docket-4kb.5 — Idle chart, clearer

Built on `feat/docket-4kb.5-idle-chart`, commit `8b168e6c6f031ecc6e73c1bf646d0240ac62b586`. The integration branch was already merged (verified ancestor); build worktree clean. Ticket in progress for coordinator close-out. No push, PR, child terminals or desktop windows.

Timeline now shows each open ticket’s title, number, state and effective idle time on one card. Day numbers line up with the strips. The legend uses the same marks as the cells. Coincident dates can show multiple edges on one fill. Longer spans group days to fit; wheel over the scale to zoom and drag to pan. Unknown idle shows age instead. Core still orders work per project, parked last. No event recording, new history or changes to the remote summary. Updated `docs/specs/docket.md` decision 34.

## Try it

In the coordinator’s updated native window, choose Tickets → Timeline. Compare the longest-idle cards at the top of a project. Wheel over the day numbers, drag the zoomed scale and reselect Timeline to reset. Click a title and close the reader. Hover an eligible ticket, choose Move to Backlog and press Escape to cancel without editing it.

To reproduce the after pictures in this checkout: `out=$(mktemp -d); DOCKET_TIMELINE_SHOTS="$out" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked timeline_captures; ls "$out"`. The fixture seeds its own temporary repository. Native GPUI only: no preview unit, URL, browser database, walkthrough or video.

## Evidence

Captured: 7f8413e5b1b02374f39e535c524f86781cb5ea55 8b168e6c6f031ecc6e73c1bf646d0240ac62b586

Whole windows, same 33 fictional open tickets, Dec 2–15, 1×. Baseline used the capture harness before changing rendering. Main checkout:

- `builds/docket-4kb.5/evidence/timeline-658/{before,after}.png` (658 × 874)
- `builds/docket-4kb.5/evidence/timeline-1198/{before,after}.png` (1198 × 907)

Compared both afters with the picked PNGs. Only strip edges differ: the prototype's left creation border took layout space, shifting subsequent cells slightly. Production draws the edge inside a uniform column, so some cells start or end about 1–2 px earlier. ImageMagick difference bounds: 318×544 at +294+279 and 397×620 at +333+236 respectively. No differences in text, order, legend, scale, card geometry or window chrome. Outside the pictured state, the production header stays pinned, approvals and single-commit explanations remain conditional, and triage controls appear on hover/focus or selection.

UX critique: composition passes for balance, gutters, card rhythm and grouping. Typography passes for scale, readability, consistency and theme type styles. The first narrow title ends in an ellipsis clear of the idle label. Brand lens skipped (no brand files).

## Verification and review

- Red: the original window lacked `33 open tickets`. Green: 12 Timeline tests and 4 focused triage tests passed. Checked painted fills and edges for 33 × 14 cells, idle order and labels, legend, opening, Park prompt, saved parking and Undo via the existing isolated triage test, scroll restoration and zoom. Measured 160-character titles and `docket-dnc.37.17` at 520, 548, 658 and 1198, including an ink check for the ellipsis.
- Standards: replaced excess flags with exclusive fill variants, fixed test arithmetic and naming, no lint exceptions. No new state machine; kept gesture and triage handlers. No open findings.
- Spec: fixed the narrow action overlay to cover whole metadata cells rather than cut through text. Preserved core idle semantics, including unknown values. No open findings.
- Risk: no changes to persistence, wire formats, public APIs, shared configuration or concurrency. Column work bounded by pane width. No open findings.
- `git diff --check` clean. Main `docket check` valid, unrelated claimed/nothing-running warnings. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0; log `.pi/gate.log`. CLI tests emitted missing evidence/recommendation warnings. Final excerpts:

```text
test result: ok. 466 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (816 tests, 0 expectations)
Ran 10 tests in 0.275s
OK
```

## Not verified

No manual desktop interaction, hardware trackpad check or macOS run. Offscreen shots do not reproduce live pointer hover; button bounds and actions were checked with headless input. Coordinator owns installation, publication and ticket closure.
