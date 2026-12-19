# docket-l4f — Design round: mockups only

**A — Marks everywhere** matches the ticket: each shortcut, the current-project picker button in either layout and every individual project row gets the same mark. **B — Shortcuts and menu only** keeps the picker button as text and chevron. In the narrow overflow example B retains a second pinned shortcut. Neither option marks the aggregate “All projects” or the parked fallback “Projects”. No change to the five-or-fewer project buttons.

## Current rendering at 648129aa4ec183250c38460087e1628f2d829632

Paths under `crates/docket-window/src/`:
- `view.rs:198–278` `repo_button` draws `t.mark(&label)` for projects listing pulls in the ≤5 layout. The `label !` fallback does not. `crate::menu::mark` is not the coloured initial.
- `theme/widgets.rs:95` `Theme::mark` uses the first character as written, 18 px square, 5 px corners, 10.5 px bold, theme identity colour and contrasting text. The 9 px gap makes the added width 27 px before caps.
- `view/picker.rs:346–442` `project_header`: no picker button mark in either layout. ≤5 uses a truncated name; >5 uses `project_label`. `view/picker/shortcuts.rs:55–66` `shortcut` also uses `project_label` without a mark. `view/picker.rs:277–335` `project_label` and `project_count` supply name, possible warning and count, not a mark.
- `view/picker.rs:443–528` `project_menu`: rows also call `project_label`; no letter marks today.

## UI — measured shortcuts (excluding picker and overflow button)

| State | Width | Today | A | B |
|---|---:|---:|---:|---:|
| Rest / menu open | 658 | 3 | 3 | 3 |
| Rest / menu open | 1198 | 3 | 3 | 3 |
| Overflow | 658 | 2 | 1 | 2 |
| Overflow | 1198 | 4 | 3 | 3 |

These are fixture results, not fixed limits. Seven fictional projects, two pinned, three with counts 3/2/1. At rest the pins have counts. For overflow the pins are separate from the counted projects; longer names stress the width budget. Current project: atlas except for wide overflow, where observatory-infrastructure-dashboard forces overflow. At 658 “+3 more need you” stays unchanged because the displaced pin has no count. At 1198 “+1 more need you” becomes “+2 more need you” in both options. Ranking, count calculation and fit algorithm unchanged.

Visual review: minor density cost above; choose B to retain both pins at 658 in this example. Long names shorten before badges, no overlap. No new hierarchy, composition, typography, colour or affordance issues seen: initials align down the menu, counts remain distinct and the chevron stays visible. Brand lens skipped (no brand files). No new loading, empty, partial or error states or copy. Data, state and flows skipped: no table, column, state or event changes.

## Evidence

Real offscreen GPUI prototype captures at 2×, cropped and captioned, current first. Folder: `~/dev/utils/docket-marks-round/.pi/design/docket-l4f/`. All six changes below use `a.png` = Marks everywhere, `b.png` = Shortcuts and menu only, in that order.

### rest-658 — bar at rest, 658 px
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/rest-658/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/rest-658/b.png?raw=true

### rest-1198 — bar at rest, 1198 px
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/rest-1198/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/rest-1198/b.png?raw=true

### overflow-658 — pinned shortcuts, 658 px
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/overflow-658/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/overflow-658/b.png?raw=true

### overflow-1198 — counted shortcuts, 1198 px
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/overflow-1198/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/overflow-1198/b.png?raw=true

### menu-658 — open picker, 658 px
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/menu-658/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/menu-658/b.png?raw=true

### menu-1198 — open picker, 1198 px
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/menu-1198/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53e57dde5c0dc313aad32a494f657cd6d3a3bb88/docket-l4f/menu-1198/b.png?raw=true

## Standards

Reviewed base through throwaway commit `84ad697a170fc77ff1d67abcc97086f4defe1e81`. Minor prototype-only shortcut: `view/picker.rs` uses a numeric variant and `cx.is_some()` to distinguish surfaces. Discard these switches and fixture visibility changes rather than port them. No Critical or Important findings.

## Spec

Ready for the choice. No missing pictures or scope changes. No fixes outstanding. Production behavior and ≤5 screenshots outside this round.

## Risk

No persistence, wire, public API, config or concurrency changes. No findings. No merge or publication of prototype code.

## Final design checks

- `cargo test --offline --locked -p docket-window --lib capture_l4f -- --ignored --nocapture` ran only the offscreen capture fixture in `input_tests/projects.rs`: 1 passed, 0 failed, 417 filtered out. 18 source frames; 12 distinct comparison PNGs inspected. All 12 matched the coordinator’s pinned blobs byte for byte.
- `git diff --check` clean. Main checkout `docket check`: valid, 0 errors, 9 warnings. No product tests or full product gate per design-only brief. No scratch terminals or live windows created.
- Remaining: coordinator presents the design choice. Ticket left in progress. Build the chosen option separately from base.
