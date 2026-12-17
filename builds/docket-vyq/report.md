## Summary

Work approvals → Needs your decision: `[chevron]Title` → `[chevron]  Title`. The title now uses the same 8 px gap as a step checkbox and its label. The button, ID, status and expanded description stay in place.

Tickets: docket-vyq
Design: docket-vyq Specified
Visual change: docket-vyq/one-line-658-dark: Separate the collapsed title from the expand button.
Visual change: docket-vyq/wrapped-1198-light: Indent all three title lines beside the expanded button without indenting the description.

## Try it

Open Work approvals → Needs your decision. Expand a card with a long title. The lines should align 8 px past the button and the description should start at the card’s original left edge. For the two comparisons, open the PNGs listed in `evidence/manifest.json` beside this report. Native GPUI, offscreen only: no preview unit, owner, URL, database, browser walkthrough or recording. No scratch terminals or windows left open.

## Evidence

Captured: 208119542c109f26312bb54967a7b2cca3d544a8 6d6184ba6af4e7fb45bdab1387d4cda531f79b0f

- Before: `proposal_layout` failed the new minimum gap assertion. The button ended at x=53 or 824 and the title started at the same coordinate.
- After: the title starts at x=61 or 832. Both proposal tests passed. The rendered test also checks the ID and button bounds across expansion and the description’s left edge.
- Compared 16 whole-window `Request::Shot` pairs using fictional rail tickets: one and three lines × 658 and 1198 × light and dark × collapsed and expanded. Pixel comparisons found no changes outside the title in the checked first-card header and description regions. The 658 layout keeps the ID/status column at x=277; the 1198 split pane keeps them below at x=798. The descriptions start at x=27 and 798 respectively.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 658 passed, 0 failed. Cargo deny: advisories, bans, licenses, sources OK. Lint floor OK (68 entries, 6 crates); text guard OK (1103 tests, 0 expectations); Python: 10 and 29 tests OK. `docket check`: valid, no errors; unrelated claimed-ticket warning for docket-pos.

## Merge Danger

**Door:** two-way

**Blast Radius:** local

The title has 8 px less room, so text near a wrap boundary can break earlier. No changes to the toggle, focus order or approval actions.

## Review notes

- Standards: no findings. `go/new.rs` reuses `gap_2()` from `steps.rs::step_heading`; no new constants, state or lint exceptions.
- Spec: no findings. The rendered regression and before/after matrix cover the requested spacing and alignment. Not tested on physical macOS hardware.
- Risk: no findings. No persistence, wire, public API, shared configuration or concurrency changes.
- Clean branch at the captured tip. Merged the requested integration base and recaptured both comparisons. All four PNGs match the previous captures byte for byte. No outstanding build work.
