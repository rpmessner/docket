# docket-xg4.24: Status vocabulary mockups

## Recommendation

**Pause bars** for Stalled and **Row badges** for Children. The bars stand apart from Ready's ring and Done's dot at small sizes. Row badges keep a child's state in view when the list scrolls. Pick the two independently: both Children pictures use Pause bars so only the layout changes.

- **Pause bars** (`pause-bars`): two vertical bars. At a glance they can imply a pause action, so keep the adjacent `Stalled` label and use them only as a state mark.
- **Short dash** (`short-dash`): one horizontal bar in the same colour and slot. It stays legible but can read as an empty value or minus sign.
- **Row badges** (`row-badges`): one list, with the status mark and word in the same column on each row.
- **Status groups** (`status-groups`): the mark and word head each group of children. This avoids repeating Done but takes more height in a mixed epic.

Both Children options show `3 of 7 done` under the epic title. The example has seven children so it can show all five states and more than one completion. The mark comparison keeps the footer `1 stalled`, the epic count and non-state content identical. The layout comparison leaves List, Board, Graph, Timeline, and the non-epic reader unchanged; it changes only Children. No pictures for unchanged surfaces.

## Pictures in evidence order

### 1. List row and filter (`list-row`)
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/list-row/pause-bars.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/list-row/short-dash.png?raw=true

### 2. Board card and lane (`board-card`)
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/board-card/pause-bars.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/board-card/short-dash.png?raw=true

### 3. Graph node, toolbar and legend (`graph-node`)
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/graph-node/pause-bars.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/graph-node/short-dash.png?raw=true

### 4. Timeline row (`timeline-row`)
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/timeline-row/pause-bars.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/timeline-row/short-dash.png?raw=true

### 5. Reader ticket state (`reader-state`)
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/reader-state/pause-bars.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/reader-state/short-dash.png?raw=true

### 6. Epic reader Children (`reader-children`)
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/reader-children/row-badges.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1c1a10285b2adc2357c9cd6e729a442933baf977/docket-xg4.24/reader-children/status-groups.png?raw=true

## UX critique

- **Affordance · minor:** Blue `Hide Done` is today's Board behaviour, not a capture mistake or an off toggle. At base `793ad202`, `board_heading` passes `shown = mode.visible(State::Closed)` as the button's active state. With Done visible the button is blue, and `Hide Done` describes the *next action*. Clicking takes the mode from `All` to `Open`, hides the column, and changes the button to `Show Done`. Separate copy suggestion: use the stable label `Show Done` if the control will retain active styling. Neither mockup changes the control.
- **Hierarchy and composition:** Align Row badges on one edge so the eye follows the states down the list (continuity). Give Status groups compact headings directly above their children (proximity); all seven children fit at 658 px. The epic count stays above both lists.
- **Information density · tradeoff:** Row badges repeat Done but keep Documents visible. Status groups reduce repetition and push Documents below the initial fold.
- **Typography:** Existing title and monospace ID styles are intact. Focused Graph shows the exact five words in its toolbar; compact widths need the Stalled count's own accessible label and tooltip in production, like the other counts.
- **Colour:** Both marks reuse the same `needs_you` ink. On the captured dark theme its measured contrast is 6.12:1 on the List pill and 8.54:1 on the Graph node. The marks and words do not rely on hue alone. No light or low-contrast theme captures in this round.
- **Brand:** No separate brand assets to review. Both reuse the shared visual-system styles.

If docket-aig renames Stalled, revisit the mark's meaning and word fit in the Graph toolbar, Board heading, List filter, Timeline column, reader badges, Children groups and footer count. If it redefines the condition, redo the fixture and precedence checks as well. No Stalled copy change is proposed in this round.

## Evidence and review

- **Changed:** Throwaway preview only in the design worktree. `status_prototype.rs` supplies the shared fixture projection and Stalled marks. Existing view renderers show the options. `scripts/status-prototype-capture.py` launches the real window against fictional Atlas data in private headless Sway sandboxes.
- **Verified:** `nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0 RUSTC_WRAPPER=/usr/sbin/sccache /usr/sbin/mise exec -- cargo build -p docket-cli --locked` passed. `python3 scripts/status-prototype-capture.py` produced 12 PNGs. Dimensions checked: 1198×800 for List, Board and Graph; 1198×900 Timeline; 658×800 for both reader scenes. Render review confirmed all five words, one stalled ticket and the epic count. The capture Sway and window PIDs were gone afterward. Herdr job terminals `t33p`, `t341` and `t346` exited; no test sessions started.
- **Standards:** Reviewed the uncommitted diff against `793ad202`. No Critical or Important findings for the preview. Uses shared marks and theme tokens, private fixture selection, existing mode transitions, and no lint exceptions. `cargo fmt --all --check` and `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5` passed.
- **Spec:** Both independent choices are pictured on all changed views in the approved word order. Fixed the initial List filter's dot fallback, mismatched Done visibility on the Board, and truncated Children groups before taking the final pictures. The prototype does not implement the production projection, remote views, the PR wording change, or acceptance tests. The all-open-children-blocked epic case is not pictured.
- **Risk:** No stored status, wire, public API or shared config changes. Capture commands used the sandbox runtime and explicit window PID. Do not merge the prototype; the production build should reuse the winning design, not the fixture wiring.
- **Gate and source:** No product gate for this design round. Offline `docket check` in the ticket repo returned `valid: true`, zero errors and five existing warnings. Source remains uncommitted as directed; HEAD is `793ad20291e89ba9098e58b966c2a83f140f1ef5`. Published picture commit is `1c1a10285b2adc2357c9cd6e729a442933baf977` on `pr-assets`, published by the coordinator only.

Design pack: `builds/docket-xg4.24/evidence/design-pack.md`.
