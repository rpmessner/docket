# docket-dnc.8 — Graph screen

Ready for Ryan’s check. Branch `feat/docket-dnc.8-graph-screen` is clean at `d07e5664b1d036eefa0be6387623f936462af09b`. No push, PR, ticket edits or changes to core, CLI, dependencies or guards.

## Try it

Run `/home/rpmessner/dev/utils/docket-graphview/target/debug/docket ui` and choose Graph. Use the arrows to switch epics. A picker leaves the full canvas for one graph and lets Reset view fit that epic alone. Epics with open work come first. In dotfiles, `dot-ttt` has three ready tickets (.19, .30 and .31) even though the top rows are finished. Click .1 to highlight .8, .6 and .15 and their connections. Scroll over it, drag, then Reset view. The footer still says Dashboard pending the board merge.

## Acceptance

- Empty repo: `target/empty.png` shows “This repo has no epics. Tickets without a parent are on the Board.” The picker test also loads an empty repo, checks open work first, and verifies a disappearing epic clears manual pan/zoom and cancels a press.
- Largest real shape: `graph::tests::largest_epic_routes_miss_every_card` recreates the dot-ttt topology (31 cards, 24 links), loads it via core, and checks every consecutive pair in every projected polyline is orthogonal and misses all card interiors at ten scales from 25% through 300%, including the compact two-line fits. The view uses the core’s layers, rows, waypoints and per-hop tracks. Rounded bends stay in gutters, one arrow per destination. Open blockers paint over closed ones, highlighted paths last.
- `pan_is_in_screen_pixels_and_zoom_keeps_the_cursor_fixed`, `fit_obeys_both_axes_and_zoom_limits` and `only_a_click_selects` passed without a window. Zoom is 25–300%, fit 25–100%; a graph larger than the viewport at the minimum needs panning. Offscreen GPUI event dispatch showed selection, 28% → 108% anchored zoom, drag without clearing selection and reset to 28%.
- Ryan’s prototype comparison is outstanding with the coordinator. No live display input, screen capture or live window launch. I did not time live redraws or verify hardware trackpad feel.

## Offscreen evidence

All paths below are under `/home/rpmessner/dev/utils/docket-graphview/target/`. GPUI HeadlessAppContext used the actual config, model, theme and shell at 2× backing scale. The temporary harness is `headless/`, run with `bash target/render.sh` from the worktree; no production test-support dependency.

| Repo | 1300×700 | 800×500 |
|---|---|---|
| dotfiles | `graph-0-1300.png` | `graph-0-800.png` |
| skills | `graph-1-1300.png` | `graph-1-800.png` |
| docket | `graph-2-1300.png` | `graph-2-800.png` |

`selected.png`, `zoom.png`, `drag.png`, `reset.png` show the interaction sequence. `wide.jpg` and `narrow.jpg` collect the six final layouts.

## Critique

- Information density, major, fixed: the 100% opening hid open tickets and the ends of chains. Fit now uses measured space and all reserved rows; reset and picker changes refit. Removed redundant Layer labels. Scanning: left-to-right rows stay aligned.
- Readability, important, fixed: tiny two-line cards were illegible, then the first compact rule dropped titles too soon. Final renders show titles at 46%, 54%, 55% and 91%. The last pass centers compact two-line cards in a minimum 27px box, with a 2px gap and even padding (`tight.png`). When even that cannot fit with row separation, only the id appears; clicking exposes the title in the header. Long titles still truncate to available width.
- Affordance, minor, fixed: added status and line keys, epic count, drag/scroll hint and Reset view. Selection and fading are visible in the interaction frames. No outstanding action-clarity issue.

## Review against 13295090a776ff10bd92116151518d0b229b66ff

### Standards — ready

One important finding fixed: `Viewport::reset` set the gesture state directly. It now sends Cancel through the exhaustive docket-fsm table. No lint exceptions. Fixed-point camera, routes and painting live in the window module. Shared changes are shell state/cache invalidation, the Graph branch and button visibility.

### Spec — ready for user check

One important stale-view issue fixed: removing the displayed epic could apply its old camera to a replacement. The regression test failed on retained manual camera before the fix and passes now. The six renders and offscreen events cover decisions 23–24; no open Critical or Important findings. Ryan’s own comparison and the later drawer/question work are outside this review.

### Risk

No core projection or wire-format change, so no separate core risk review. The window caches `graph::build` until a repo, file or live snapshot changes. This API also enumerates build documents; a document read error can surface as a graph error. The coordinator should check the shared `view.rs` Graph branch and `lib.rs` invalidation after the parallel board merge.

## Commits and final gate

- `42d067b73faa921dfeea450c2f05a4bac2da5ab0` — interactive epic graph and tests.
- `788d2b15693e8571e138062f422e3c5de1fb0f19` — readable fitted titles, gesture reset and picker regression test.

- `d07e5664b1d036eefa0be6387623f936462af09b` — compact spacing and projected clearance checks.

All three commits passed hooks. `docket check` returned `{"valid":true,"errors":[]}`. `scripts/gate.sh` exited 0 after review fixes; full output in `target/gate-final.log`. Format and Clippy clean, every Rust suite passed (13 window tests including five graph tests). Final lines:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (71 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.234s

OK
```
