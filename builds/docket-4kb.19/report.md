# docket-4kb.19: Timeline triage mockups

**Below opens on row hover or keyboard focus, not selection.** The action line belongs to the row so moving onto a button keeps it open. It adds 36 px below the strip. Column keeps row height fixed but leaves less room for the title. Both show Copy number beside the hovered ID only, and the shared Parked in Backlog receipt with Undo on another row.

Throwaway prototype `5ee4de14d1c535262856b162c12d39e8b9775f7a`, based on `2fd6f308348f421de606d9f0131b70f93299d91e`. No product build, push or PR. Folder: `~/dev/utils/docket-triageround/.pi/design/docket-4kb.19/`. All six local PNG blob IDs match the coordinator’s `pr-assets` pin.

## UI and evidence

Both changes use `today` for Before, `column` for three Rail icons before idle time and `below` for three labeled Rail buttons underneath. Icon names and tooltips: Still wanted, Move to Backlog, Close as stale. The copy icon uses Copy number.

### triage-658

Before
Image: https://github.com/rpmessner/docket/blob/7318806cbbb74bca4c9f3f4eb53c09839735f76c/docket-4kb.19/triage-658/today.png?raw=true

Column
Image: https://github.com/rpmessner/docket/blob/7318806cbbb74bca4c9f3f4eb53c09839735f76c/docket-4kb.19/triage-658/column.png?raw=true

Below
Image: https://github.com/rpmessner/docket/blob/7318806cbbb74bca4c9f3f4eb53c09839735f76c/docket-4kb.19/triage-658/below.png?raw=true

### triage-1198

Before
Image: https://github.com/rpmessner/docket/blob/7318806cbbb74bca4c9f3f4eb53c09839735f76c/docket-4kb.19/triage-1198/today.png?raw=true

Column
Image: https://github.com/rpmessner/docket/blob/7318806cbbb74bca4c9f3f4eb53c09839735f76c/docket-4kb.19/triage-1198/column.png?raw=true

Below
Image: https://github.com/rpmessner/docket/blob/7318806cbbb74bca4c9f3f4eb53c09839735f76c/docket-4kb.19/triage-1198/below.png?raw=true

## Measurements and critique

GPUI headless window at 1× with a mouse move over `docket-dnc.37.17`, a 160-character title, a 90-character epic title and 33 open tickets across six epics. Inspected every full window at native size. Heights end between cards: 900/857 px for Before and Below, 940/897 for Column. Before covers all 340 px of the narrow strip and the final 380 of 880 px at 1198. The number stayed intact in these Before captures.

Both proposals retain all 14 cells at x=283–623 or 283–1163. Column clears the strip by 6 px above, Below by 13 px below. Copy ends at x=180, status starts at 199. Fixture assertions verified ordered, disjoint action targets inside the row, Copy clear of status, and Undo below its strip and clear of the receipt text. No cut glyphs or spill in the options.

- Composition and density, major fixed: removed the old overlay, including a duplicate in the first Column render. Color, fixed: accent wash keeps neutral days distinct from the hovered card.
- Affordance, minor tradeoff: Column’s layers symbol needs its tooltip. Below spells out the actions and marks close in red. Fitts’s law: 32×32 desktop targets beside the content, not just the 16 px glyphs.
- Hierarchy and typography: no new issues. Idle times stay aligned and titles use native ellipses. Brand lens skipped: no mood, voice or tokens document.

## Data, state and flows

Skipped: no schema, state machine or event changes. These are two static presentations of existing hover and success states. Empty, unavailable, saving, reason, confirmation and error paths stay as they are and are not pictured.

## Standards

Open on the throwaway prototype only: Clippy rejected `Result::ok` at `timeline/view.rs:210` and flagged long functions at `timeline/view.rs:200` and `input_tests/pane_pulls/timeline.rs:20`. Do not port these fixture branches. Review against the base covered `timeline/view.rs` and `input_tests/pane_pulls/timeline.rs`. Rail kit, theme, bundled Lucide icons and shared receipt reused. No protected files changed.

## Spec

Both proposals and Before at each width. The fixture stages the receipt and controls, not a write. Declined to judge actual keyboard transitions, Copy, Undo, other screens and record changes: implementation follows the owner’s pick.

## Risk

No changes to persistence, wire formats, APIs, shared configuration or concurrency. The test-only layout is tied to the fixture IDs and must not merge.

## Verification and remaining work

`TRIAGE_ROUND={today,column,below}` individually with `cargo test -p docket-window --locked triage_round`: one passed, zero failed each. `git diff --check` clean. Main checkout `docket check`: valid, unrelated warning for docket-4bo.13. The coordinator waived the full gate for mockups after it started. Stopped the gate script after format passed. The already-running Clippy child finished with the failures above. No full suite or subsequent gate stages ran. No scratch terminals or desktop windows. Next: owner pick, then a separate implementation build.
