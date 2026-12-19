# docket-4kb.11 — ticket reader design round

**Recommend Bookends** for long tickets. At the minimum split it gives the body 115 more pixels at the same window height. The tradeoff: only the ticket number stays in view as you read. Choose Masthead if keeping the full title in sight matters more.

Mockups only. Throwaway commit `e4fd767f5431856d1d786cdc7a3a3299cc8ff00e` against `54801811124c59f3cb0c927a8e9f59c67fc37d3b`. No product release, PR, scratch terminals or live windows. The coordinator pinned the pictures at `25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a`; all 12 local PNG blob hashes match that commit. Folder: `~/dev/utils/docket-readerround/.pi/design/docket-4kb.11/`.

## Reproduction

`input_tests/reader_park/round.rs::reader_baseline` opens the Board ticket. At 1198 (normal and minimum split), `view/panes.rs` places the Decisions strip above the reader. At 658 the ticket tabs remain above it. This leaves 39 px of the pane uncovered immediately on opening. The list itself is replaced, not overlaid; no underlying rows reproduced. Coordinator confirmed the exposed strip matches the screenshots.

Scroll until the Created line crosses the body top. With no rule and the same fill on both sides, the first 9.5 px of the 19.5 px line disappear. Body tops at 900 high: narrow 397.5, 658 290, 1198 276 px. The open fixture has Created only, not Closed. See local `today-narrow.png`, `today-658.png`, `today-1198.png` (not for attachment).

## Design pack

Data: skipped, no schema change. State: skipped, no new event or state table. Flows: skipped, neither changes. UI: both options replace the pane including its view tabs, leave app navigation outside it, and pin the ticket number and Close. Close restores the prior view. A 2 px rule changes from muted to accent when scrolled. No new copy, loading or error states. Empty, missing, partial and error handling remain product responsibilities; captures show a loaded open ticket only. Document viewer excluded.

### Masthead

Fixed title, approval state and actions above the body. Each change below shows rest then half scroll.

reader-narrow
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-narrow/masthead.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-narrow/masthead-scrolled.png?raw=true

reader-658
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-658/masthead.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-658/masthead-scrolled.png?raw=true

reader-1198
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-1198/masthead.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-1198/masthead-scrolled.png?raw=true

### Bookends

Title scrolls with the body; approval state and actions stay at the bottom. Each change shows rest then half scroll.

reader-narrow
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-narrow/bookends.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-narrow/bookends-scrolled.png?raw=true

reader-658
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-658/bookends.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-658/bookends-scrolled.png?raw=true

reader-1198
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-1198/bookends.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25982f4c5db3c3288fda8a5f5d2fcbf13d86ee9a/docket-4kb.11/reader-1198/bookends-scrolled.png?raw=true

## Measured checks and critique

Real GPUI offscreen windows at 1×. Synthetic data: 30 tasks across six epics including a 90-character epic name; the board shows the selected epic's five tasks. `docket-dnc.37.17` has a 120-character title, six blockers, two dependents, twelve documents, prose and notes. `reader_options` ran separately with READER_ROUND=masthead and bookends. It checks the pane extends from y=46 (89 at 658) to 32 px above the window bottom, the rule spans the pane, and Close, Approved, Move to Backlog, Approval and the scroll viewport are inside it and pairwise disjoint. It checks offset within 1 px of half travel, then clicks Close and verifies Board returns.

Inspected every image at full size. Heights chosen for whole lines at both stops, not edited pixels. Blank rows from viewport top/bottom to text (RGB channel >60), rest then halfway:

| Change | Masthead: window, rest, half | Bookends: window, rest, half |
|---|---|---|
| reader-narrow (299 px pane) | 1198×890, 4/18, 13/2 | 1198×826, 5/4, 6/18 |
| reader-658 | 658×998, 5/6, 12/19 | 658×1018, 5/9, 8/20 |
| reader-1198 (418 px pane) | 1198×878, 5/3, 19/10 | 1198×904, 5/12, 8/15 |

Composition/visual hierarchy: major exposed navigation and missing edge addressed with a full opaque surface and distinct header (figure-ground). Density: 184 px Approval forced a third row; 132 px keeps the buttons together. Color/affordance: strengthened secondary outlines with theme muted, kept approval check and label. Typography: fixed clipped lines in initial captures by choosing whole-line stops; no claim that arbitrary scroll positions snap to lines. No other visible issues in the reader. Brand lens skipped: no mood, voice or tokens document. Existing Board ellipsis remains intentional.

## Review and verification

- Standards: fixed Clippy issues, extracted bar and original layout; no new transitions or lint exceptions. No open blocking findings.
- Spec: fixed initial half-glyph captures and checked the full matrix. No open mockup gaps. Not judging product readiness, short-window behavior or unpictured action dialogs.
- Risk: no persistence, wire, public API, shared config or concurrency changes. Variant selection is test-only. Existing reader tests and both capture runs passed.
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Window 482 passed, 0 failed; advisories/bans/licenses/sources OK, lint floor 68 entries/6 crates, boundary OK, text guard 859 tests/0 expectations, Python 10 OK. `docket check` valid; unrelated docket-4bo.13 claimed/nothing running warning.

Remaining: coordinator presents the choice. Retire this prototype; build the selected design separately, including existing failure and feedback states. Do not merge this branch.
