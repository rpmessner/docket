---
id: docket-yye
title: "Right-click menus in the window"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-bak"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Right-click menus on cards, rows, chips, tabs, evidence, steps, linked tickets, pull request cards and selected text, in the picked style (icons, shortcut hints); keyboard access; no approval or answer reachable from a menu. Gate 0."
---

## Why
Owner, 2026-12-14: "we're not using the right mouse button at all for anything, it'd be nice to have some menus". Nothing in crates/docket-window handles the right button today.

## What
A design pass first (design ticket): which things get a menu and what is in each, shown as renders before anything is built.
- Candidates: ticket card and list row (open, copy id, copy path, hold or release, open its build terminal in Herdr, open pull request); pull request card (open on GitHub, copy URL, view screenshots, send back); question card (copy id, open ticket, open evidence); step (copy command, mark done); tabs and the project and machine chips; selected text (copy).
- Rules: every menu action also exists as a visible control or key; destructive or owner-only actions keep their confirm; the keyboard can open the menu.
- Use the same menu widget Herdr uses if docket-bak adopts that library; otherwise draw one matching it.

## Acceptance
- [ ] Renders of each menu at both widths, picked by the owner
- [ ] Built with rendered input tests using real right-button presses

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Owner decision 2026-12-14 (docket-q-deb0241960eb626a): own widgets composed like Herdr, no widget library. The right-click menu is docket's own overlay, modelled on Herdr's mods/menu (31 px rows, 7 px radius, 14 px icons, shortcut labels).
