# docket-n0r.5: Projects menu redesign (design round 2, mockups only)

Prototype in the real window's code (throwaway, committed on `design/docket-n0r.5-projects-menu` at `04f069a5`, never published). Captured in a private headless Sway with made-up projects, never the owner's window. 1600 wide, light, tight crop of the menu. Full pack: `~/dev/utils/docket/builds/docket-n0r.5/evidence/design-pack.md` (replaces round 1's; the settings-screen views are kept).

## What the owner asked for, applied to all three options

- The type dropdown is gone from the menu. Each project's settings now live behind the Settings icon. A project that has a type today keeps it as the template it "Starts from" (assumption; tell me if it should work differently).
- Park, Pin and Settings are icon buttons with tooltips. One control does one thing.
- Reordering is drag and drop; the ↑ ↓ buttons and place numbers are gone. The hint line gains "Drag ⠿ to reorder".
- Bring back is redrawn. The settings screens are untouched.

## Options

- **A, icons at rest.** One line per project: grip, name, then Settings, Pin and Park icons, always visible. Parked projects collapse into "Parked · 2"; opened, each has a labelled Bring back button.
- **B, hover reveals.** Two lines per project: name and "Starts from Production · 2 changed". The icons and grip show only on the hovered row; a pinned project keeps a small pin mark. Parked projects are dim rows in the list, with a Bring back icon on hover.
- **C, pin column and chip tray.** One line: pin toggle at left, name, Settings and Park at right, grip at the far edge. Parked projects are chips in a tray under the list; clicking a chip brings it back.

Recommendation: **A** for the owner's stated goals (clean, icon buttons, nothing hidden). Pick B if you want the settings summary visible; C if misclicking Pin for Park worries you.

## Changes (one menu state each; Before, then A, B, C)

1. `menu-open`: the menu at rest.
2. `menu-hover`: the pointer on one row, with its tooltip (A: "Project settings", B: "Park tideline-api", C: "Pin tideline-api"). Before shows today's menu with the pointer on a Park button.
3. `menu-drag`: notes-app lifted, its slot dimmed, a drop line between harbour-reports and tideline-api. Before has no drag; it repeats today's menu.
4. `menu-parked`: the parked projects and Bring back (A opened, B hovered row with the tooltip "Bring back field-notes", C chip hovered with its tooltip). Today's Before already lists the parked rows.

## Left out, and why

- 800 dark: the menu is a fixed-width panel, 440 px or less, so the layout is the same as at 1600.
- The settings screens: unchanged, per the owner.
- A drag across the Parked divider, drag auto-scroll and keyboard reordering: noted in the pack, not drawn.
- A project whose settings can't be read: still the menu's error line; no new picture.

## Findings

- Drag is a static drawing. The real build uses gpui's drag source and drop target, with a `docket_fsm::machine!` table for browsing, dragging, saving and failed (see the pack's state view). The prototype ignores that rule on purpose.
- Pin and Park icons are next to each other in A; at 28 px each, a miss changes the wrong thing. C's split is safest; B hides the targets until hover.
- Tooltips are the only labels for the icons. In the real window they need a keyboard path too (an accessible name on each button, which the prototype sets).
- A pinned project is a filled accent pin and an unpinned one an outline pin; the tooltip says Unpin or Pin.
- The menu is narrower (440 versus 560/660). Running-project tags ("2 running") are not drawn in the prototype and need room in the real build.
- The window footer says "Herdr offline" and "Check-ins: 1 stale"; that is chrome without Herdr running, not this design.
- Skills run: design-pack, prototype, ux-critique, ux-laws, ui-patterns. No code gates apply: the prototype is throwaway and nothing from it ships.

## Pictures

Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-open/before-menu-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-open/a-menu-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-hover/before-menu-hover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-hover/a-menu-hover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-drag/before-menu-drag.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-drag/a-menu-drag.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-parked/before-menu-parked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-parked/a-menu-parked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-open/b-menu-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-hover/b-menu-hover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-drag/b-menu-drag.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-parked/b-menu-parked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-open/c-menu-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-hover/c-menu-hover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-drag/c-menu-drag.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e243d29d1b75fa3352c74e03d509ad681122d37f/docket-n0r.5/menu-parked/c-menu-parked.png?raw=true

## Verification

- `cargo build -p docket-cli` passes; all 16 pictures were viewed after the final capture. No tests were run: the prototype is throwaway and is never merged.
- No gate applies.
- `code-review` was not run: nothing from this branch ships, and the real build gets its own review.
