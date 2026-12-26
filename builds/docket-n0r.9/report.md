# docket-n0r.9 design round: draft (no Image: lines yet)

Mockups only; nothing is built, nothing published. Branch is thrown away at retire.

## Surface
The window has no settings screen yet (docket-n0r.5 is not built), and the Projects menu has no Settings button. I drew on the approved layout D mockup of the settings screen (`~/.cache/owner-chat/settings-mockups`, spec decision 51), copied to `/var/tmp/docket-n0r.9-settings-sync/mock/`, and captured it with headless Chrome. That is not the real window and not a private Sway, since there is no real surface to capture. Data is made up. Light uses docket's LIGHT palette values from `theme.rs`; dark is the mockup's palette.

## Changes (folders under `.pi/design/docket-n0r.9/`)
- `sync-1600/` at 1600 light: `before-settings-1600`, `a-synced-1600`, `a-here-only-1600`, `a-disagree-1600`, `b-synced-1600`, `b-here-only-1600`, `b-disagree-1600`
- `sync-800/` at 800 dark: the same seven names ending `-800`

"Saved here only" shows two causes so both wordings are seen: 1600 is no private repository yet ("Settings stay on this machine until you create the private repository", with a Set up the repository button); 800 is offline ("Saved here. Not on your other machines yet. They sync when this machine is back online", with Try again). Either cause works under either option.

## Options
- **A, header badge + banner.** A badge beside History says Synced, Saved here only, or 2 settings to decide. For anything but synced, a banner sits under the header. The disagreement banner names each setting, both values, which one applies now, and two buttons.
- **B, bottom line + question in place.** A status line sits along the bottom of the settings screen. A disagreement is answered on the setting: two cards (this desktop, my_mac), the stricter marked "applies now", "Keep this" on each. The step shows an orange "Decide" marker.

## Recommendation: B
- The question sits next to the setting it is about, so the owner sees both values and the effect in one place, and several disagreements do not pile up into one tall banner.
- Synced stays quiet: one muted line, no banner. The header is already full at 800 (title, template, changed count, History); A's badge fits only because the "Builds run by the coordinator" text is hidden.
- Cost of B: the status line can be below the fold on a short window, and a disagreement on a setting in a step you have not opened is found only through the "Decide" marker and the status line's "2 settings to decide". A is more visible at a glance.

## Findings
- Per spec decision 42, the stricter value applies meanwhile: the select/cards show it and mark it.
- "One control does one thing": Keep buttons only answer the question; the select still edits the setting.
- No tab bars. Narrow layout (under 700) not drawn; the steps-first behaviour from decision 53 is unchanged.
- Open for the owner: whether "Set up the repository" belongs on this screen or only as a docket step (decision 50 calls it one owner step). I drew a button as a placeholder.
- Still undrawn: a failed sync after a successful save (distinct from offline), and a disagreement on a setting that exists only on one machine (excluded by this ticket).
- The saved-here-only wording after a successful retry ("Synced") is not pictured separately.

## Prototype
Throwaway at `/var/tmp/docket-n0r.9-settings-sync/` (mock, shot.sh). No product code changed; no gate.

## Regrouped changes (as published)
The question tool takes before/after pairs, so the pictures are regrouped into five changes, one per state and width: `synced-1600`, `here-only-1600`, `disagree-1600`, `here-only-800`, `disagree-800` (`synced-800` left out). Each before is a copy of the before-settings picture. Originals are in `.pi/design/n0r9-old/`.

Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/synced-1600/before-synced-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/synced-1600/b-synced-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/here-only-1600/before-here-only-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/here-only-1600/b-here-only-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/disagree-1600/before-disagree-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/disagree-1600/b-disagree-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/here-only-800/before-here-only-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/here-only-800/b-here-only-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/disagree-800/before-disagree-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/disagree-800/b-disagree-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/synced-1600/a-synced-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/here-only-1600/a-here-only-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/disagree-1600/a-disagree-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/here-only-800/a-here-only-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f65480681af3d546457f800ff9c89ae24e570103/docket-n0r.9/disagree-800/a-disagree-800.png?raw=true
