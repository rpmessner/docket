# docket-4kb.2 — Decisions toggle mockups

I recommend **tab-row**. It replaces Focus tickets where people already look, beside the panel it hides. **Top-bar** is better for repeated toggles: the pointer can stay put. It moves the project controls left and puts the waiting badge on the same row as the project count.

## UI and evidence

Source: `~/dev/utils/docket-toggleround/.pi/design/docket-4kb.2/toggle-1198/`. Each option maps to both `toggle-shown` and `toggle-hidden`. Verified the five published Git blobs against the captures. The coordinator filed Before only under `toggle-shown`; there is no separate hidden Before at this pin.

Before — toggle-shown, today.png
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.2/toggle-shown/today.png?raw=true

tab-row — toggle-shown, tab-row-shown.png
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.2/toggle-shown/tab-row.png?raw=true

tab-row — toggle-hidden, tab-row-hidden.png
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.2/toggle-hidden/tab-row.png?raw=true

top-bar — toggle-shown, top-bar-shown.png
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.2/toggle-shown/top-bar.png?raw=true

top-bar — toggle-hidden, top-bar-hidden.png
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.2/toggle-hidden/top-bar.png?raw=true

Real GPUI offscreen windows, 1198×918 at 1×, same List fixture: 30 tasks across six epics, 160-character title, 90-character epic and docket-dnc.37.17. Four questions, no pending work approvals. The current renderer supplies the Before. No compositing, captions or tooltip overlays.

## Data, state and flows

Data skipped: no table or column changes. State and flows: no changed events, transitions or new workflow. Both invoke the existing desk Focus event (`desk.rs`, 6044963): split → focused tickets → split. Dragging stays separate. Below 860 px there is no split or toggle; Tickets and Decisions switch views and Focus is refused. Checked the tab round trip at 658 px.

Tooltips: “Hide decisions” / “Show decisions”. No dedicated toggle shortcut exists on this base. F6 focuses the divider for resizing; `docket ui send focus` is a CLI action. As agreed with t1fx, use Rail's Enter/Space on keyboard focus, no new binding. Mouse toggles exercised both ways; keyboard and hover not separately exercised on these pictures. Hidden uses the existing total (zero omits the badge, 10+ displays 9+). No new loading, partial or error states.

## Visual checks

- Affordance, minor, fixed: the arrow was tiny at 16 px. Bundled Lucide 0.468.0 panel-right-close/open now draw at 20 px on 32 px Rail faces. Fitts’s law: kept a 140×32 pointer target, covering the previous 105×30 and 139×30 targets. The fixed top-bar position avoids a 417 px return trip.
- Composition, fixed: initial viewport cut a bottom row. Inspected all five final pictures at full size. No overlap, mid-glyph cuts or overflow. The tab-row face starts at x=738 or 1155, ends at 770 or 1187, leaving 4 px before the inner edge. Top-bar face stays x=1147–1178, y=13–44. Both hidden badges are 17×18 with 4 px to the icon face. The 8 px drag gap stays clear. Pixel hashes from y=98 down match within each state, including Before for shown.
- Colour: measured foreground/background contrast 5.34:1 shown, 10.17:1 hidden, 6.12:1 badge. Blue marks visible, arrows change direction, orange counts waiting items. Hierarchy, typography and density: no outstanding defects; the top-bar count repetition is the tradeoff above. Brand lens skipped: no mood, voice or tokens file.

## Review and verification

Throwaway commits b732fcd6a159f1ec59bcce50a9bd404298586a1f and 62111cb45fe521b93170b0f1e3d466b7615a3a9d vs 604496354c97b0652ff5667eef25360787e9fac1. No push or product build for installation.

- Standards: fixed the first gate's disallowed Cell, diagnostic prints and oversized render function. Placement now belongs to the fixture desk. No open findings.
- Spec: fixed fixture overcount and clipping. Both options and all five images verified. No open mockup findings.
- Risk: no persistence, wire, public API or shared config changes. Capture test passed with size and decision-total assertions. After lint fixes, new renders matched exactly except generated question IDs. If top-bar wins, budget its width before fitting a crowded project picker (`view/picker.rs`); many-project layouts were outside this round.
- `scripts/gate.sh` was already running when waived. Final exit 0: window 504 passed, 0 failed; text guard ok (881 tests, 0 expectations); Python 10 OK. `git diff --check` clean. Main checkout `docket check` valid, unrelated claimed-ticket warnings. No scratch terminals or live windows started.

Remaining: owner pick and separate implementation. Retire this prototype; do not merge.
