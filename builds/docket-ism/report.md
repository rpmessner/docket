# docket-ism design round: hidden project with running builds

Mockups only. Throwaway prototype at `179d5760` on `design/docket-ism-hidden-tab-design` (never published). Pictures come from the offscreen GPUI renderer with made-up projects and builds, not the owner's window. Folder: `~/dev/utils/docket-worktrees/docket-ism-hidden-tab-design/.pi/design/docket-ism/`.

## Options

- **A, running chip (recommended):** a separate quiet chip beside `Projects`: spinner icon and `5 running` (wide) or `5` (below 900 px, tooltip "5 builds running in hidden projects"). It counts running builds in hidden projects only. `+N more need you` stays as it is. Click opens the existing project list with the hidden running projects first and highlighted, each row tagged `N running`; Enter picks the first. Footer `6 running in all projects` is also clickable and opens the same list with every project that has builds running (the 5 hidden and the 1 visible), so the counts add up to the footer.
- **B, running count on the Projects button:** no new control; the button reads `Projects · 5 running` and opens the same list, running projects first.

## Changes and pictures

| Change (folder) | Width / theme | Pictures |
|---|---|---|
| `topbar-1087` top bar with the hint | 1087 dark | `before`, `a-running-chip`, `b-projects-badge` |
| `topbar-1198` top bar with the hint | 1198 dark | `before`, `a-running-chip` |
| `topbar-658-light` top bar with the hint (wrapped bar) | 658 light | `before`, `a-running-chip`, `b-projects-badge` |
| `opens-1198` what the chip opens | 1198 dark | `before` (nothing to click), `a-running-chip` (list after click) |
| `footer-1198` footer count as a route | 1198 dark | `before` (count is inert text), `a-running-chip` (list after clicking the count, footer visible) |
| `both-1087` hidden project that needs you and has builds | 1087 dark | `before`, `a-running-chip` |
| `both-658-light` same | 658 light | `before`, `a-running-chip` |

16 pictures. B is shown only in the top bar; its click lands on the same list as A.

## Findings

- Today, with five pinned projects and the last hidden, the bar is silent: `before` shows no sign of the project's 5 running builds beside a footer that says 6.
- **The hint costs tabs.** Any new mark takes room from `fit_tabs`. At 1087 and 658 A pushes two more tabs (herdr, form-engine-next) behind `+2 more need you`; B pushes one. At 1198 A pushes two, and Pairing falls back to its icon. This is the real price and the owner should weigh it. A cheaper compact form (icon and count only) is already used under 900 px.
- **Both case (`both-*`):** when the hidden project also needs the owner, A shows two chips (`+3 more need you`, `5 running`) that lead to the same project. It reads, but it is noise. B has no duplication. Either click lands on the same list with that project first.
- Icon-only `5` at 658 is cryptic without the tooltip; the word costs about 45 px and would hide one more tab.
- Footer route: the count becomes clickable (hand cursor only, no visual change) and does not touch the limit menu to its right. Discoverability is low, so it is a shortcut, not the main hint.
- `fit_tabs` today ignores running builds; implementing means passing running-by-project into it and reserving room for the chip, as the prototype does with a fake table. Real per-project counts exist: `Limits::capacity(prefix, …).repo_running` already counts per project prefix. Sibling docket-nwi.61 (dead agents stop counting) feeds the same number.
- Prototype caveats: running counts come from a made-up table; keyboard route is the existing picker (arrows, Enter, Esc); no global shortcut was added.

## Not done / open

- No tests, no product build, nothing kept.
- Gate: none for a design round (branch is thrown away).

Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-1087/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-1087/a-running-chip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-1087/b-projects-badge.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-1198/a-running-chip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-658-light/a-running-chip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/topbar-658-light/b-projects-badge.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/opens-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/opens-1198/a-running-chip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/footer-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/footer-1198/a-running-chip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/both-1087/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/both-1087/a-running-chip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/both-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/234a9f87a67426d88e6728de495eb163a6dddc8e/docket-ism/both-658-light/a-running-chip.png?raw=true
