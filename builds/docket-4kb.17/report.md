# docket-4kb.17 — Rail controls for steps and pull requests

Mockups only. Question `docket-q-4ae8329c8ecbc14d`. I recommend **Grouped**: the two step pictures sit together for comparison and the run links say what they open. **Rail** gives each picture more room in pull details and keeps secondary tools in a consistent right-hand column. Both fix the command overlapping Copy. Neither changes the approval or step action rows.

Source: `758421511cfea3d3dd696118acd99117c276d9b7`, crates/docket-window/src/{steps.rs,steps/rich.rs,pulls/view.rs,pulls/checklist.rs,pulls/checklist/grid.rs,pulls/images.rs,kit.rs}. Throwaway commits `f9fcda4`, `54d5d41`, `4f87a38`. No publication of code, no product build for trial, no scratch terminals or desktop windows opened.

## Design pack

Data: skipped; no table or column changes. State: skipped; no state table or event changes. Flows: skipped because both are unchanged. These are static renderings, not wired interactions.

### UI — option → change map

Every folder has `today.png` (Before), `rail.png` and `grouped.png` in that order. Folder: `~/dev/utils/docket-detailround/.pi/design/docket-4kb.17/`. Coordinator published only the PNGs at `de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1`.

- steps-658 / steps-1198: Rail stacks pictures with zoom tools, uses a Copy icon and puts Result beside the draft. Grouped pairs the pictures, labels Copy with an icon and puts Result above the draft. Both keep the file name as a link, show failed delivery separately from image Retry and use a counted project-wide history disclosure.
- pull-detail-658 / pull-detail-1198: Rail aligns external-link tools at right, puts the count disclosure at left and labels larger previews below. Grouped has labelled View run links, a right-side count, three grouped design statuses and labels above compact previews. Both show two blocking failures and one advisory out of six checks; passing CI jobs stay hidden. Three fixed design checks and the open three-change grid remain distinct from CI.
- pull-list-658: Rail shows the busy Refresh icon and zoom tool beside picture counts. Grouped uses a labelled busy Refresh and a named screenshots link. Both keep Checking… inside the approval button. Refresh is on the list only, as on base. No reordering.

State copy for the real build: retain “Nothing needs you here.” / “No open pull requests.” / “No description provided.”; keep available content while checking or refreshing. Keep image Retry in place during “Loading image…”, show “Cannot load <file>.” on failure, and restore the preview on success. Keep the command unchanged on the clipboard; show “Copied” in the same slot. Retain delivery receipts and the draft on save failure. Retain “Checking design evidence…”, “Cannot check design: …”, missing-item rows and “Design evidence ready” with counts. Name icon-only tools on hover and keyboard focus: View image, Copy command, View run, View screenshots, Refresh. Jump links have no disclosure chevron. Only pictured states were rendered; keyboard, tooltip, motion and retry transitions require the real build.

## Inspection and verification

Real offscreen GPUI `Request::Shot` with the server's capture_motion guard, scale 1. The fixture has 30 tickets in six epics, a 90-character epic, docket-dnc.37.17, and asserts title/command/document lengths 120/160/60. Thumbnails use existing kit captures as sample evidence. Inspected all 15 whole windows at full resolution; 15 distinct SHA-256s. Final rerender of `input_tests::pull_buttons::detail_round` for today, rail and grouped passed three times; `diff -qr` and Git blob comparisons matched all 15 published files.

**Known Before defect:** both steps/today captures deliberately show the base single-line command crossing Copy and clipping at the panel edge, as agreed with t1fx. No other visible overlaps, cut glyphs or overflow. The 160-character command wraps to three lines in both options. RGB scan (brightest channel >130) from command ink to Copy's left edge: Rail 58/25 px, Grouped 24/41 px at 658/1198. Across the 15 windows the last bright content was at least 43 px above the bottom frame; the split gap at x=574 was uniform through the body in all six wide captures. Narrow detail height 1420, wide 1360, steps 1100, list 950.

UX critique: Major readability/affordance issue fixed by reserving Copy space and wrapping whole arguments in theme mono. Minor composition issue fixed by giving the last screenshot caption room above the footer. Minor density/hierarchy issue fixed by aligning failure outcomes and keeping “Does not block approval” explicit. Fitts: 32 px icon faces, not glyph-sized targets. Proximity: keep Copy with its command and View run with its check. Colour: no issue found; status colours have text or symbols. Brand lens skipped: no mood, voice or tokens document. No new flow to evaluate.

## Standards

Fixed: Clippy flagged test exclusions and the forge boundary found host literals in fixture modules. Base controls now compile in tests and sample URLs live in input_tests.rs. No open Critical or Important findings; no protected files changed.

## Spec

Fixed: real command overlap and narrow detail crop in the options. Coordinator clarified the fifth list change, the existing three design checks, failed/advisory-only CI and Retry for image failure only. No open design blockers. Declined to judge live input on mock controls: out of scope.

## Risk

No persistence, wire, public API, shared configuration or concurrency changes. Static variants are test-only; do not merge this branch. Existing window tests passed on the base path. The fixture uses a sibling assets checkout; the pinned images are the durable deliverable. For implementation, test exact copy bytes, keyboard names and busy-slot stability. Suggestions only: consider a detail Refresh if users need to recheck without going back; consider manual retry for definitively failed notifications only, without repeating a saved result or resending an uncertain delivery.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 after fixes. Window 527 passed, 0 failed. CLI sample-question test emitted missing evidence/recommendation notices. Final output:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (905 tests, 0 expectations)
Ran 10 tests in 0.279s
OK
```

Main-checkout `docket check`: valid, zero errors; unrelated stale ticket and inactive claim warnings. Worktree clean. Remaining: owner pick, then separate implementation.

## Evidence

### steps-658
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/steps-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/steps-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/steps-658/grouped.png?raw=true

### steps-1198
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/steps-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/steps-1198/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/steps-1198/grouped.png?raw=true

### pull-detail-658
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-detail-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-detail-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-detail-658/grouped.png?raw=true

### pull-detail-1198
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-detail-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-detail-1198/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-detail-1198/grouped.png?raw=true

### pull-list-658
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-list-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-list-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de2fe99a9185a5d8f307d9eff61b7a4ef44f46d1/docket-4kb.17/pull-list-658/grouped.png?raw=true
