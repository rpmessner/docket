---
id: docket-iim
title: "Update indicator and one-click relaunch when this machine is behind the desktop"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-tzs"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 343."
---

## For you
When the docket on a Mac (or any machine following the desktop) is behind the desktop, the window shows it the way browsers do, and one click updates and relaunches. Updating happens in the background; the click only relaunches, with windows and drafts kept.

How other apps do it, as a starting point for the design options:
- Chrome: an "Update" pill at the right of the toolbar. It turns from green to orange to red as the update gets older (about 2, 4 and 7 days). Clicking it relaunches Chrome with tabs restored.
- Firefox: a small green arrow badge on the main menu button, with a "Restart to update Firefox" item at the top of the menu. A popup appears only after a long delay.
- VS Code: a badge on the gear (Manage) button and a "Restart to Update" item in its menu.
- Slack and Discord: download quietly; a thin banner or small icon says the update is ready, with a Restart action.

What they share: the download is automatic and silent; the indicator is small and stays out of the way; it grows more insistent only with age; the restart is one click and restores state; it never interrupts work in progress.

## Why now
Owner, 2026-12-17: "when the mac verison is otu of date, we should have some kind of visual indicator like how browsers do when you need to restart/upgrade and we should automate the whole upgrade/relaunh process throguh a button in the interface; well maybe not a litral button, check out how chrome/firefox/other apps do this". Today Mac installs are only updated when someone reruns the install script by hand.

## Touches
The window's update indicator and its menu or click action. The local updater in the approved bootstrap spec (docs/specs/bootstrap.md, decisions 5–7, merged in PR 303), which already plans a background build of the desktop's revision and a relaunch that keeps windows and drafts. The spec currently says the relaunch happens automatically and silently; this request puts a visible indicator and a one-click relaunch in front of it. The spec needs amending to say which applies (automatic, click, or automatic only when idle), and the far tab's version line should use the same words.

## Leaves alone
How the update is fetched and built (decided in the spec), work_mac enrollment rules (the owner enables updates there himself), skills and dotfiles updates (docket-tzs note f960114c3a07).

## How to check
On a Mac that is one merge behind the desktop: the indicator appears after the background build finishes; clicking it relaunches into the desktop's revision with the same windows and drafts; the indicator then disappears. With the build failed, the indicator says so and offers nothing that relaunches into a broken build. Captures of each state for the owner.

## Risk or cost
Depends on the bootstrap spec's local updater, which is not built yet. Changes one decision in an approved spec, so the spec change needs the owner's answer.

## Visual change
Yes

## Notes
- 2026-12-17 user: [instruction cec189522d0d] Owner answered docket-q-64921f1ae64ea5c5 (2026-12-17): "Indicator; relaunch only when I click it (like Chrome and Firefox)". Amend docs/specs/bootstrap.md decisions 5-7 through a records/spec PR: the local updater still fetches and builds the desktop revision in the background, but a running window does not relaunch by itself; it shows a small browser-style update indicator and relaunches (keeping windows and drafts) only on the owner click. A closed window still updates on disk for next launch. Far-tab version line wording to match. Then design options for the indicator (with captures) on docket-iim before building. Combine with the pending docket-tzs note f960114c3a07 (paired skills/dotfiles updates) in the same spec amendment if convenient.
- 2026-12-17 user: 2026-12-17 owner picked Pill (docket-q-69f974f4bcdadfaa, proposal 156a8806...). Mockups kept on local branch design/docket-iim-art.
