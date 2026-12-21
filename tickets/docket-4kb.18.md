---
id: docket-4kb.18
title: "Rail kit on viewers, compare and right-click menus"
type: task
status: closed
priority: 3
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 243 merged into the integration branch at a5f7de3; combined gate on the identical tree f09b09b exited 0; installed and the window relaunched"
---

## For you

The picture and document viewers (Previous, Next, Fit, Close, Paired or Single, Before and After, open outside) and the right-click menus use the Rail kit: icon buttons with tooltips for the viewer tools, one menu style.

## Why now

On 2026-12-15 you wrote: "see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site", and picked the Rail control kit (docket-q-5461dd04c82bdfda). Pull request 234 applied it to the List, step cards and the pull request card; the inventory in builds/docket-4kb.1/inventory.md lists what is left.

## Touches

Viewers, the compare screen and context menus.

## Leaves alone

What the viewers show and the existing keyboard shortcuts.

## How to check

Before and after captures at 658 and 1198 with long text: every control matches the kit sheet; each icon-only control has a tooltip and a name for the keyboard; actions that change records keep their words; nothing overflows.

## Risk or cost

Many small controls change shape at once; each screen's existing input tests must still pass.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
- 2026-12-15 user: 2026-12-15: right-click menus split out to docket-4kb.20 (docket takes one design pick per ticket and the menu is the same under both viewer options). This ticket is the viewers and compare only.
