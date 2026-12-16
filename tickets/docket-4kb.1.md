---
id: docket-4kb.1
title: "Control kit: icon buttons, toggles and grouped choices instead of large text buttons"
type: feature
status: closed
priority: 1
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 234 merged: Rail kit on the List, step cards and pull request card; combined gate 0; installed at 3bc6d6b. Unconverted controls are follow-up tickets from builds/docket-4kb.1/inventory.md."
---

## For you

A small, consistent set of controls for the whole window: icon buttons with tooltips, on/off toggles, grouped choices (for filters and sort), compact menus. You pick the look once; the other parts of this pass use it.

## Why now

On 2026-12-15 you wrote: "we have a lot of little visual issues … the board and timeline tabs could use a redesign; the list is ok, the graph could use a redesign for the controls at the top; the focus tickets button should be more like an icon that hides the sidebar; see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site". The round starts with an inventory: every button in the window, its words, size and where it sits, so you can see which would become icons and which must keep words.

## Touches

Shared button and control styles; the toolbars of every screen where the kit is applied. Also settles two inconsistencies found on 2026-12-15: the two kinds of step card put their buttons on different sides in a different order and word the agent's next step differently; and Board, Backlog and Work approvals reserve about 123 px for a hidden Copy number control.

## Leaves alone

What each control does. Primary actions that change records (Approve, Done, Send back) keep their words. Screen layouts beyond their toolbars.

## How to check

Every icon-only control has a tooltip and an accessible name with the old words, is at least as easy to hit as before, and is reachable by keyboard. The same action looks the same on every screen. The two kinds of step card match.

## Risk or cost

Icons without words can be harder to learn: anything destructive or rarely used keeps its words. New icons are bundled Lucide ones.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Created without an approved epic
