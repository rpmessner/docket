# docket-dnc.37.12 — Drag the split divider

Try `target/debug/docket ui` in docket-divider. Drag the line across the Graph, press Escape before releasing, then try F6 and Left/Right (10 px). Double-click restores 65%. `docket ui send split 60` sets the ticket share; `docket ui state` reports `split_basis_points: 6000`. `docket ui send split reset` restores 6500. Target the intended PID if several windows are running.

## Design

The layout machine is unchanged. `divider.rs` uses `docket_fsm::machine!`; the application runs the returned effects. The hitbox is 8 logical pixels, the line 1. The cursor is ResizeColumn. Hover uses accent, drag foreground, focus an accent ring. Window-level move, release and exit listeners follow the press beyond the moving hitbox.

| Event | Idle or Hover | Dragging |
| --- | --- | --- |
| Move | Hover | Dragging, preview |
| Leave hitbox | Idle | Dragging |
| Press | Dragging, remember share and grab offset | refuse Busy |
| Release | refuse NoPress | Idle, preview final position and commit |
| Cancel | Idle | Idle, restore start |
| DoubleClick | Idle, reset and commit | refuse Busy |

Escape, pointer loss, deactivation and hiding the split cancel a drag. The live share belongs to the window, not the repo. `$XDG_STATE_HOME/docket/window-split` stores basis points alongside the interaction journal. Separate live windows do not track one another; the last saved preference seeds the next launch. Missing or malformed state defaults to 65%. Commands accept 1–99, and rendering clamps without rewriting the requested share.

- **Tickets 548 px:** 32 px horizontal gutters + three 12 px gaps + four 120 px columns with Done shown. The normal three-column Board gets 164 px per column at the stop.
- **Decisions 300 px:** the border and list/row padding leave about 251 px for the action line, including a measured 76 px Approve button, ticket link and gap. Branch metadata wraps separately. Both tabs and count fit. Total 848 differs from 860, so the existing narrow threshold stays 860.

## Evidence and UX critique

Scratch PID 1367820 on workspace 15 silent, separate runtime/state/config, fake alpha checkout and stub gh. Verified PID, runtime and repo before driving. Closed it; final Hyprland check found only PID 847318 with runtime `/run/user/1000`, not the scratch runtime. No real decisions or approvals. Live shots used the control interface to reach the stops. Hover and held drag shots used actual GPUI pointer events in headless sessions at the same logical sizes (2× raster, default palette), without moving the owner's pointer.

| Size | Live Board + Pulls | Rendered pointer states |
| --- | --- | --- |
| 1198 × 689 | [default](evidence/owner-reset.png) · [left](evidence/owner-1.png) · [right](evidence/owner-99.png) | [hover](evidence/dnc3712-owner-hover.png) · [left drag](evidence/dnc3712-owner-left.png) · [right drag](evidence/dnc3712-owner-right.png) |
| 2536 × 1392 | [default](evidence/wide-reset.png) · [left](evidence/wide-1.png) · [right](evidence/wide-99.png) | [hover](evidence/dnc3712-wide-hover.png) · [left drag](evidence/dnc3712-wide-left.png) · [right drag](evidence/dnc3712-wide-right.png) |

Composition — balance, whitespace, rhythm and grouping pass. Tab rules align across the split. At the right stop the list becomes taller but Approve stays inside its row. At the left stop the Board headings and controls fit. Affordance — clickability, state visibility and CTA clarity pass. Pixel samples show accent #89B4FA on hover and foreground #CDD6F4 while dragging, one logical pixel at both stops. Discoverability: a quiet line at rest does not advertise double-click or F6; README documents both. Cursor appearance was not inspected on the owner's desktop.

## Verification

Red: rendered tests initially failed with missing Divider. The keyboard test caught a missing initial focus path. Green: seven rendered tests and a TABLE test cover live clamps and grab offset, Escape, pointer loss, keyboard, restart at different widths, Focus and narrow, double-click, commands, question scroll during wheel input and both selections, default Graph refit and manual pan isolation in both directions. `scripts/gate.sh` exit 0, 132 window tests passed. `docket check`, hooks, CLI build, help and `git diff --check 770415a...HEAD` passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (252 tests, 0 expectations)
Ran 10 tests in 0.285s
OK
```

## Review against 770415ad713b0a6dd319a98d1f7a83818fd24a88

Standards — ready. No protected files, dependencies, suppressions or platform boundary changes. Drag and layout are separate tables. Test restart reuses the existing headless window constructor.

Spec — ready. Both interfaces and the pointer use the same width calculation. No approval or question content changes. Risk: a new optional action needs the new window binary; the additive state field defaults when reading older replies. Persistence is best effort on write failure (stderr); no cross-window synchronization. Real GitHub actions and publication were out of scope.

- `b7177624abf3221596a993a23e210c32e76b2f72` — implementation and tests
- `8b8d493be59d878d90eb3d7e66a6f175abc74d27` — README

Clean branch `feat/docket-dnc.37.12-drag-divider`. No push, PR or merge.
