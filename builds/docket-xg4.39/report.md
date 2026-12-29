# docket-xg4.39 — Offline machine tab icons

## Options and recommendation

- **Leading slashed server (recommended):** Replace the normal leading server with a 15 px slashed server; hovering the tab shows “Unreachable.”
- **Trailing unplug:** Keep the leading server and add a 14 px unplug icon after the name; hovering the tab shows “Unreachable.”

Both pictures keep the full long name and show Ash, Elm, and Fir without scrolling in the three-machine fixture. Before, the long name truncates, Elm’s status clips, and Fir is offscreen. Leading uses one mark rather than two and leaves more room for the next name. Trailing preserves the familiar server silhouette, but the extra marker makes a row of offline machines busier and can look like a separate control.

The [design pack](evidence/design-pack.md) compares all six visual lenses. The existing tooltip placement can overlap the row below and, with the pointer higher on the tab, cover part of the machine name. For the selected option, keep the whole tab as the hover target and anchor the tooltip just below the tab. Keep the mark non-interactive.

## Evidence

Folder: `~/dev/utils/docket-xg4.39-offline-icon/.pi/design/docket-xg4.39/`. Verified 16 distinct decoded PNGs, captured in native private headless Sway at 1198 px dark and 658 px light with fixture data. Crops are 488×51 or 488×88. All 16 local blobs match the published `pr-assets` pin. The hovered one-machine `before.png` is also the tooltip baseline for its theme: the old tabs have no tooltip.

### One offline, dark
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/one-dark-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/one-dark-1198/leading.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/one-dark-1198/trailing.png?raw=true

### One offline, light
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/one-light-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/one-light-658/leading.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/one-light-658/trailing.png?raw=true

### Several offline, dark
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/several-dark-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/several-dark-1198/leading.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/several-dark-1198/trailing.png?raw=true

### Several offline, light
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/several-light-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/several-light-658/leading.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/several-light-658/trailing.png?raw=true

### Hover, dark
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/tooltip-dark-1198/leading.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/tooltip-dark-1198/trailing.png?raw=true

### Hover, light
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/tooltip-light-658/leading.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1db24b8e5689b507b123eaa328b8f43f6d539940/docket-xg4.39/tooltip-light-658/trailing.png?raw=true

## Review notes

- **Standards:** No findings in `git diff 29730edb...HEAD`. The private variant selector only changes rendering. It uses the existing tab, theme tokens, SVG registry, and tooltip without introducing a state transition or lint suppression.
- **Spec:** No blocking findings. The prototype keeps `{name} Unreachable` in `rail_tab` and leaves reachability, tab selection, and reachable markup unchanged. The unchanged accessible label was checked in the diff, not with a screen reader. The shared before capture and tooltip placement observation are noted above.
- **Risk:** Not triggered. No persistence, wire format, public API, shared config, or concurrency change.

## Verification and remaining work

- Throwaway commit: `7b7a1892f20d73fe3b745b0e57d8efe1a80a50e4` on `proto/docket-xg4.39-offline-icon`. No product code published.
- The brief lists no final gate for this design round. `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --locked --offline` exited 0. At the final HEAD, `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo fmt --all --check` and `git diff --check 29730edbf4c0191cd17c404208c147a63857b16d...HEAD` exited 0. The main checkout’s `docket check` returned `valid: true` and no errors, with existing queue and ticket-age warnings. No Rust tests or full gate were requested or run.
- Herdr terminals `t69m` (compile), `t69t` (capture matrix), and `t69z` (hover recapture) exited 0. No test-agent sessions or preview. All owned window and compositor PIDs exited; Hyprland lists no scratch Docket window.
- Owner picks an option before implementation. Verify actual screen-reader output and the tooltip anchor in the real build. Retire this branch; do not merge it.
