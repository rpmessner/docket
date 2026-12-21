---
id: docket-2hu
title: "Footer Build limit menu stays open when clicking away"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 384."
stage: "end"
---

## For you
The Build limit menu in the footer (Global and Repo rows with − / + / Clear) stays open when you click elsewhere in the window. After the fix it closes when you click anywhere outside it, or press Escape. A click on one of its own buttons leaves it open, so you can press + several times. The Check-ins menu beside it, and any other footer menu built the same way, behaves the same.

## How to check
Open Build limit, then click on the question card behind it: the menu closes and the click doesn't act on the card. Open it again, press + twice: it stays open and shows the new value. Open it and press Escape: it closes. Do the same for the Check-ins menu. A window test covers the outside click, Escape and an inside click.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
