# docket-4kb.14 — top bar mockups

Recommend **segments**. The same solid accent identifies Local and docket even when you scan across the window. **Tabs** uses a quieter accent wash and a 2 px underline on both. Both keep five project shortcuts in order, put the Projects menu after them instead of repeating docket, and name the unreachable machine's state. At 658 the tradeoff is 44 px of ticket space for a second row in the same panel. At 1198 both groups fit on one row.

Folder: `~/dev/utils/docket-topbarround/.pi/design/docket-4kb.14/`. For both changes: Before → today.png; segments → segments.png; tabs → tabs.png. All six files matched the coordinator's pinned Git blobs byte for byte.

## topbar-658 — Before, segments, tabs
Image: https://github.com/rpmessner/docket/blob/6eacc2e469254e3c4a9004a4cffdf36ce98f5b54/docket-4kb.14/topbar-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/6eacc2e469254e3c4a9004a4cffdf36ce98f5b54/docket-4kb.14/topbar-658/segments.png?raw=true
Image: https://github.com/rpmessner/docket/blob/6eacc2e469254e3c4a9004a4cffdf36ce98f5b54/docket-4kb.14/topbar-658/tabs.png?raw=true

## topbar-1198 — Before, segments, tabs
Image: https://github.com/rpmessner/docket/blob/6eacc2e469254e3c4a9004a4cffdf36ce98f5b54/docket-4kb.14/topbar-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/6eacc2e469254e3c4a9004a4cffdf36ce98f5b54/docket-4kb.14/topbar-1198/segments.png?raw=true
Image: https://github.com/rpmessner/docket/blob/6eacc2e469254e3c4a9004a4cffdf36ce98f5b54/docket-4kb.14/topbar-1198/tabs.png?raw=true

## Evidence and critique

Real GPUI Shell::shot at 1×, 658×826 and 1198×835. Scratch data: six epics, 30 tasks including docket-dnc.37.17, long titles, work_mac unreachable, five projects including form-engine-next, docket third with 9+. Before uses the base renderer: at 658 it scrolls shortcuts and ellipsizes the picker; at 1198 it repeats docket. Inspected all six full windows at native size. No mid-glyph clipping, overlap or popovers. RGB centerline scans measured 2 px between adjacent choices and 10 px before Projects. At 658 the picker ends at x631/637 (segments/tabs), inside the right border x651; at 1198 both end at x1180 inside x1191. Narrow rows y16–47 and y54–85 leave 6 px between faces.

Affordance review: state visibility (major in Before) fixed by matching selection shapes and colors across groups (Law of Similarity). Discoverability (minor in first draft) fixed by moving Projects down beside shortcuts at 658. Tight right margin on narrow tabs fixed by reducing horizontal padding to 4 px. Clickability and action clarity pass for the pictured resting states. No behavior or keyboard claims.

## Standards
Throwaway 75583ddc20a44b0076b8ffd081fc976d0bf700d1 against 604496354c97b0652ff5667eef25360787e9fac1. Fixed Clippy findings: replaced thread-local Cell with test-only picker state, used create-new fixture writes and save_capture, separated base header. No open critical or important findings. No protected files changed.

## Spec
Both options cover both changes. Only the named fixture is prototyped. No production behavior, picker contents, or ordering change. Owner pick and real implementation including input, tooltip, overflow and other-state checks remain. No Try it or scratch terminals.

## Risk and verification
No wire, persistent record, public API, shared configuration or concurrency changes. Never merge this branch. Focused `cargo test --locked -p docket-window --lib topbar_round -- --ignored`: 1 passed, 0 failed. Re-render matched all header pixels; only the generated question ID varied at 1198 (x858–973, y202–211). Window fmt check, Clippy --tests --locked -- -D warnings and git diff --check passed. Main docket check valid, no errors; unrelated claimed/nothing-running warnings 4bo.13, 4kb.10 and 4kb.11. No full gate per t1fx's mockup-round instruction.
