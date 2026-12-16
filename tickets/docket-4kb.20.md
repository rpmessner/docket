---
id: docket-4kb.20
title: "Right-click menus in the Rail kit's menu style"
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
close_reason: "Pull request 240 merged into the integration branch at 7584215; combined gate on the identical tree e3dcc12 exited 0; installed and the window relaunched"
---

## For you

Every right-click menu in the window uses the Rail kit menu: a rounded panel, an icon before each item, the item under the pointer highlighted, and shortcuts aligned at the right.

## Why now

On 2026-12-15 you picked the Rail kit and asked to "replace a lot of these large buttons w/ icon buttons or prettier controls". The viewers ticket (docket-4kb.18) drew this menu too, but it is the same under both of its options and docket takes one design pick per ticket, so the menu is split out here with its picture already made.

## Touches

Context menus: copy, preview, open, switch project, tab selection, pin and unpin, resend and send back.

## Leaves alone

What each menu item does and every existing shortcut. The viewers themselves (docket-4kb.18).

## How to check

Before and after captures of a menu at 658 and 1198; every menu in the window uses the same style; keyboard use of the menu is unchanged.

## Risk or cost

Small; one shared menu style.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
- 2026-12-15 user: From the mockup round (docket-4kb.18 report, 2026-12-15): in the pinned menu picture the shortcut hint on the highlighted row ("Enter") measures 4.3:1 contrast. The real build uses the foreground colour for the hint on the highlighted row so it passes 4.5:1; name that as a difference from the picture.
- 2026-12-15 user: From the mockup round (2026-12-15): the pictured kit menu rows are 32 px high; two existing tests assert exactly 31 px (menu.rs lines 23 and 174 at the round's base). The real build changes the row height on purpose and updates those two assertions, saying so in its report.
