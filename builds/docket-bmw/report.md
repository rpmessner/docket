# docket-bmw · PR checklist design round

**Recommend Summary.** It saves 549.5–708.5 px on a passing card. When two changes need fixes, both descriptions stay visible and the other four are counted. Choose Table if every check must be visible without a click. Grouped saves another 90 px over Table on the passing fixture but only when widths repeat.

Throwaway commit `2767c90f95da14aafb0492b2a81b8dd5e167608b` on `design/docket-bmw-pr-checklist`, reviewed against `36b32670b27d0f91d8d89bbf427ad718741427bb`. Test-only GPUI layouts under `crates/docket-window/src/pulls/checklist/` and capture fixture under `src/input_tests/wake/marked_pull/`. No product build, PR, push, live windows or child terminals. Do not merge.

## Design pack

Data: skipped, no table or column changes. State: skipped, no machine or state event changes in these static views. Flows: skipped, both Data and State skipped.

### UI

From `pulls/checklist.rs` and `pulls/view.rs` at the base above: today each change repeats all three labels, with text capped at 320 px. The existing wrapping row puts the ticks beside the descriptions at 658 and below them in the narrower split pane at 1198 in this fixture.

All three proposals use the same real six-change PR fixture (3–30 words per description). Passed has 12 pictures. Problem omits reader-658 After and supplies a 9,392,320-pixel menu-1198 Before against a 9,000,000 limit. Green check = passed, amber empty square = missing, red cross = replace. The problem rows come first with full text and the existing picture failure reason. The original per-picture Retry, viewer and approval rules stay unchanged. Unmarked: no panel. Checking and failed checks retain “Checking design evidence…” and “Cannot check design: …”. No new empty state.

- **Summary**: “Design evidence ready · 6 changes · 12 pictures” and “Show changes”; when blocked, “Not ready · 2 of 6 changes need fixes” and “Show 4 passed changes”. The proposed open view uses Table. Disclosure is a mockup, not a wired control.
- **Table**: one heading row, six names and fixed Visual / Before / After columns. Passed descriptions truncate with ellipsis and a hover tip. Problem descriptions take the full width below the name.
- **Grouped**: same checks, four names. Reader and menu each have 658 and 1198 subrows with independent checks and a shared description. History and badge have no width suffix.

### Card measurements

GPUI `pull row` bounds, logical px, not screenshot heights. At 658 the card is 631 px wide; the 1198 split window gives it 391 px. Baseline windows were taller to fit the whole original card. The reference files `.pi/design/today-658.png` and `today-1198.png` are local only.

| Change | Today | Summary | Table | Grouped |
|---|---:|---:|---:|---:|
| passed-658 | 764.5 | 215 | 521 | 431 |
| passed-1198 | 923.5 | 215 | 521 | 431 |
| problem-658 | 870.5 | 481.5 | 631.5 | 577.5 |
| problem-1198 | 1052 | 517.5 | 667.5 | 613.5 |

### Capture checks and critique

`cargo test -p docket-window --lib --locked round::render` with BMW_LAYOUT=today/summary/table/grouped, a fresh BMW_OUT directory per run and BMW_HEIGHT=1360 for today or 940 for options. All four passed, including the Approve target present only on success. Whole offscreen windows reduced from 2× to logical size, no crops or overlays. Inspected all 14 final PNGs at full size. No collisions, mid-glyph clipping or overflow. Pairwise bounding-box check on 156 visible tick cells: zero intersections, all inside card bounds. Centers x=506/554/602 at 658, 1046/1094/1142 at 1198. Lowest option card ends at y=848, 60 px above footer. Bounds retained in `.pi/design/final/<layout>/*.txt`.

- Composition and density, important, fixed: grouped failure text wrapped in a narrow sliver and pushed the footer explanation out of view. Full-width explanations reduced problem-1198 from 703.5 to 613.5 px.
- Hierarchy and rhythm, minor, fixed: centered checks drifted relative to names. Top-aligned first checks across rows (UX laws: continuity). Failure signs and reasons lead, then the checks and action.
- Typography, minor tradeoff: the tight split summary uses 11.5 px for one-line fit, 13 px in the wider card. Verify larger font settings in the chosen build. No clipped glyphs at fixture scale.
- Colour: no issues. Theme foreground signals against panel: green 11.03:1, amber 12.91:1, red 7.08:1, muted 6.49:1, accent 7.79:1. Signs distinguish statuses without hue.
- Affordance: no visual issue; blue chevron and verb distinguish disclosure from primary action. Keyboard, hover and actual toggle behavior not verified in static captures. Brand lens skipped: no mood, voice or tokens document. No multi-step flow changed.

## Review and verification

**Standards:** fixed fixture lint violations (JSON construction, output writes, string formatting and count arithmetic). No open blocking findings. Only test code and cfg(test) entry point. No lint exceptions.

**Spec:** fixed grouped overflow and vertical alignment above. Twelve distinct renders; six-change count, two full failures and four passed changes accounted for. No open mockup findings. Live interactions are outside this round.

**Risk:** no persistence, shared configuration, wire, public API or concurrency changes. Synthetic proposal and image checks run against the isolated fixture. No product behavior to release. Do not reuse the fixture-only width matching or failure classification as general production logic.

**Gate:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Format, clippy, 792 Rust tests (0 failed, 0 ignored), deny, lint floor, `text guard ok (800 tests, 0 expectations)`, `Ran 10 tests … OK`. CLI fixture printed missing evidence/recommendation warnings. Full output `.pi/design/gate.log`. Main checkout `docket check`: valid, zero errors; unrelated docket-4bo.13 warning. Clean worktree. Remaining: coordinator files the pictured choice; real implementation follows owner selection.

## Pinned evidence

Folder: `~/dev/utils/docket-prcard-round/.pi/design/docket-bmw/`. All 12 PNGs byte-matched coordinator pin `0892cf9970ca349dc2a22b52ec922ac3520fba69`. Each option maps in order to passed-658, passed-1198, problem-658, problem-1198.

### Summary
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/passed-658/summary.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/passed-1198/summary.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/problem-658/summary.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/problem-1198/summary.png?raw=true

### Table
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/passed-658/table.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/passed-1198/table.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/problem-658/table.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/problem-1198/table.png?raw=true

### Grouped
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/passed-658/grouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/passed-1198/grouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/problem-658/grouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0892cf9970ca349dc2a22b52ec922ac3520fba69/docket-bmw/problem-1198/grouped.png?raw=true
