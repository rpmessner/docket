# docket-iim — update indicator mockups

**Recommend the machine-bar pill.** It names the action beside Local, leaves the ticket board in place and gains a solid fill and explicit age after several days. The thin banner explains what happens to drafts before the click, but costs 44 px of board height. Both leave relaunch to the owner. Only verified Ready shows an action. After a draft write finishes, restore Ready and wait for a new click. Hide the indicator on verified success. No dialog or automatic relaunch.

## Evidence

Local: `~/dev/utils/docket-update/.pi/design/docket-iim/<option>/<change>.png`. Published: `docket-iim/<change>/<option>.png`. Each option maps to the same seven changes below. All are whole-window Request::Shot captures of a fictional rail project, 810 px high. Ages are illustrative.

### fresh — 1198 dark

Pill: quiet green outline around “Relaunch to update” beside Local.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/fresh/pill.png?raw=true

Banner: a short note about windows and drafts beside Relaunch.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/fresh/banner.png?raw=true

### aged-wide — 1198 dark

Pill: five days ready, solid amber, same starting position.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/aged-wide/pill.png?raw=true

Banner: five days in the message and a filled Relaunch button.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/aged-wide/banner.png?raw=true

### fresh-narrow — 658 light

Pill: the short action fits between Local and project shortcuts.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/fresh-narrow/pill.png?raw=true

Banner: the reassurance and action still fit on one line.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/fresh-narrow/banner.png?raw=true

### aged — 658 light

Pill: the longer five-day action fits without moving Projects in this fixture.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/aged/pill.png?raw=true

Banner: a stronger amber button and five-day label above the board.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/aged/banner.png?raw=true

### relaunching — 1198 light

Pill: plain “Relaunching…” replaces the action after the click.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/relaunching/pill.png?raw=true

Banner: progress text names the windows and drafts, with no second action.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/relaunching/banner.png?raw=true

### failed — 658 dark

Pill: red text identifies the failed update build and retry, no relaunch.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/failed/pill.png?raw=true

Banner: Docket will retry the failed build automatically, no relaunch.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/failed/banner.png?raw=true

### saving — 658 light

Pill: “Can’t relaunch · Saving draft…” replaces the action during a write.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/saving/pill.png?raw=true

Banner: explains the draft write and asks the owner to try again after saving.
Image: https://github.com/rpmessner/docket/blob/ad92cf72f179dccdf7461c4cb43a8c5d7916443d/docket-iim/saving/banner.png?raw=true

## Review notes

- Standards vs 1c1937b2: throwaway GPUI views and an ignored capture fixture only, using existing theme colors and shot helper. No Critical or Important findings. Discard prototype 9db56ea4a49507b93fe438a41e1674f4e9fe4cac, do not merge. Capture helper requires a fresh output directory.
- Spec: both options cover the five requested states, including no relaunch on failure or write. No changes to the far tab or updater. No Critical or Important findings.
- UX: fixed drifting pill position by anchoring it beside Local, gave the banner a 6 px gap and replaced “paused” to avoid implying automatic restart. No remaining clipping, typography, color-only status or false button issues seen in the pictured states. Minor density tradeoff: banner shifts the board; choose the pill to avoid it. No brand guide found.
- Risk: no persistence, wire, public API or shared config changes. No live updater or interaction tested. On implementation reserve pill width before fitting shortcuts, check crowded machine bars and keyboard focus, then verify actual restoration on Mac. Owner choice and implementation remain separate. No terminals or live windows launched.

## Verification

`cargo test --offline --locked -p docket-window update_pictures -- --ignored`: 1 passed, 0 failed, 652 filtered out. `magick identify`: 14 PNGs, 658×810 or 1198×810. All 14 matched the pinned pr-assets blobs byte-for-byte with `cmp`. `git diff --check` clean. Main checkout `docket check`: valid, no errors, unrelated claimed-ticket warnings. No product gate or Try it for this mockup round.
