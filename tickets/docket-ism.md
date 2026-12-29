---
id: docket-ism
title: "A project with running builds can lose its tab with no hint"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #600: the Projects button counts running builds in hidden projects"
kind: break_fix
stage: "end"
---

## For you
When a project with running builds has no visible tab, the window tells you so, and you can get from the running count to the projects those builds are in.

## Why now
On 2026-12-25 the footer said 6 builds were running in all projects, but no visible project tab seemed to have any. Five were in one project whose tab had been dropped because the window was too narrow. Nothing on screen hinted at it.

## Touches
- The project tabs in the top bar and the overflow button that stands in for hidden ones
- Possibly the footer's running count, as a way to see builds by project

## Leaves alone
- Which projects are pinned, and their order
- The count of things waiting for you on each tab
- The slot limit and its menu

## How to check
Pin five projects, start a build in the last one and narrow the window until its tab disappears. The window shows that a hidden project has a build running, and one click or key press gets you there.

## Risk or cost
More marks in an already tight top bar. Mockups come first, at narrow and wide sizes.

## Visual change
Yes

## Details
- `fit_tabs` in `crates/docket-window/src/view/picker/shortcuts.rs` counts only hidden projects that need the owner, so a hidden project with running builds adds nothing to the overflow button.
- Seen at a window width of 1087 px with five pinned projects.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
