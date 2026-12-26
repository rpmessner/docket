# docket-n0r.5: Project settings screen (design round, mockups only)

Prototype in the real window's code (throwaway, on branch `design/docket-n0r.5-settings-screen`, never published). Captured in a private headless Sway with made-up projects, never the owner's window. Layout D, no tab bars, one control does one thing. Pictures are the real window's look at 1600 wide (light), 800 wide (dark) and one short window (1600 x 520, light).

## Changes

Each change is one state at one width. "Before" is today's nearest screen: the Projects menu (there is no settings screen today), at the same width and theme.

1. `menu-entry-1600`: the screen opens from the Projects menu. Each project row gets a narrow **Settings** button beside the project-type button, which stays until every project has moved over. To keep names from being cut off, the menu is 100px wider (660 instead of 560).
2. `everyday-1600`: the everyday screen. Steps card on the left, grouped Before the build, After the build, After the merge, Not yet here. Changed steps carry a "changed" pill. The header reads "Starts from Production · 2 changed" and "Saved here. Not on your other machines yet."
3. `unsaved-1600`: a setting edited and not saved. "2 unsaved changes" bar with Discard and Preview and save. Each edited row shows an "unsaved" pill and "Template: no limit [Use this]". The first "What will happen" example shows the new line and "Was: …".
4. `preview-1600`: "Preview: 2 changes". A Stricter block ("starts now", with the open pull request and running build it touches) and a Looser block ("only for builds that start later"), an optional Why field, and "Saving writes exactly what is shown above." with Keep editing and Save.
5. `failed-1600`: saving failed. "Couldn't save: the settings folder is read-only. Your changes are still here." Edits and the bar stay.
6. `everyday-800`: narrow (dark). The steps list fills the window; picking a step opens its detail with "‹ All steps".
7. `unsaved-800`: narrow (dark), detail view with unsaved edits and the examples panel under the choices.
8. `short-1600`: a short window with unsaved edits. The first "What will happen" example stays visible; the other two collapse to "2 more examples below".

## Left out, and why

- **Loading** ("Loading settings…"): a single line on an empty screen; captured, nothing to decide.
- **New project** ("Nothing changed"): the everyday screen with no pills and every choice on the template; captured, same layout as everyday.
- **"Saved on this machine only"**: decision 53's words appear in the header of every state, so every picture shows it.
- **Dark at 1600 and light at 800**: same layout; the 16-picture cap went to states instead.
- **Real project switching, sync status beyond "Saved here…"**: out of scope per the brief (docket-n0r.9).

## Findings

- A project's settings fit one screen with a steps card and one pane. Nothing needed a tab bar.
- "What will happen" has to be a fixed panel below the choices. In the short window it keeps its first example and collapses the rest; otherwise it was scrolled out of reach.
- The `wash` tint helper falls back to plain grey when contrast fails, so Stricter and Looser use a 4 px coloured left edge instead of a tinted fill.
- The prototype ignores the house rule for nontrivial state (a `docket_fsm::machine!` table). It is a state file read on each render. The real build should use the spec's state tables for loading, unsaved, preview, saving and failed.
- The type button stays beside Settings. The wider menu needs checking at the narrowest window width; the 800 "before" picture shows the row without Settings.
- The window's footer shows "Herdr offline" and "Check-ins: 1 stale" in these captures; that is the real window's chrome with no Herdr running, not part of this design.

## Pictures

Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/menu-entry-1600/before-menu-entry-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/menu-entry-1600/a-menu-entry-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/everyday-1600/before-everyday-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/everyday-1600/a-everyday-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/unsaved-1600/before-unsaved-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/unsaved-1600/a-unsaved-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/preview-1600/before-preview-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/preview-1600/a-preview-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/failed-1600/before-failed-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/failed-1600/a-failed-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/everyday-800/before-everyday-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/everyday-800/a-everyday-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/unsaved-800/before-unsaved-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/unsaved-800/a-unsaved-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/short-1600/before-short-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c834963ce098a6f5f18277c3ae26df6afcb2d54f/docket-n0r.5/short-1600/a-short-1600.png?raw=true
