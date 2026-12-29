# docket-cuj design round (draft, no Image: lines yet)

Throwaway prototype on `design/docket-cuj-menu-arrows` (picker.rs behind `DOCKET_PROTO`, plus an ignored capture test). Nothing kept. Made-up data, headless GPUI render (the window test harness), not the owner's window.

## Pictures (`.pi/design/docket-cuj/<folder>/<file>.png`)
- menu-1198/: before-menu-1198.png, a-menu-1198.png, b-menu-1198.png (dark).
- menu-658/: before-menu-658.png, a-menu-658.png, b-menu-658.png (light).

## Options
- **A, saved order (recommended):** the menu opens through the normal path (first list empty), so place numbers, arrows and type button return on every non-parked row. The "N running" label stays beside the name. Hidden running projects sit at their saved place.
- **B, running on top:** same rows, running projects sorted ahead of the rest. Place numbers show the true saved place (3, 1, 2, 4, 5). Arrows still move within saved order, so pressing up on the top row changes its number but not its position.

## Findings
- Before: with a running project the menu is the short 382 px panel, rows are `[badge name N running] Park Pin`, and the others are alphabetical, so saved order is invisible, not only unchangeable.
- Both options widen the panel from 560 to 660 px (clamped to the window, 634 px at 658) whenever running labels show, so the name keeps its room: `form-bench-perform…` at 1198 and `form-bench-perf…` at 658, as long as today's. Place, badge, name, count, "2 running", arrows, type, Park and Pin fit on one row at both widths.
- B's mismatch between row position and number is the reason to prefer A.
- Footer: at this base the footer's "N running in all projects" is a plain label; I found no code path where it opens the Projects menu, so nothing is pictured for it. The "+N more need you" list is unchanged.
- Type buttons read "Unknown type" because the fixture projects have no type.

## Recommendation
A. The real change is small: `open_running_picker` keeps `first` empty and tracks the running set separately for the label.

## Images
Image: https://github.com/rpmessner/docket/blob/8ad336caff2a3d611cb2c37986f3d80ee32fd0cc/docket-cuj/menu-1198/before-menu-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ad336caff2a3d611cb2c37986f3d80ee32fd0cc/docket-cuj/menu-1198/a-menu-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ad336caff2a3d611cb2c37986f3d80ee32fd0cc/docket-cuj/menu-1198/b-menu-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ad336caff2a3d611cb2c37986f3d80ee32fd0cc/docket-cuj/menu-658/before-menu-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ad336caff2a3d611cb2c37986f3d80ee32fd0cc/docket-cuj/menu-658/a-menu-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ad336caff2a3d611cb2c37986f3d80ee32fd0cc/docket-cuj/menu-658/b-menu-658.png?raw=true
