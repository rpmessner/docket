---
id: docket-xg4.29
title: "Footer numbers name their scope; actions name what they do"
type: feature
status: closed
priority: 2
parent: docket-xg4
blocked_by: ["docket-xg4.24"]
related: []
supersedes: []
discovered_from: docket-xg4.21
labels: ["design"]
created: 2026-12-17
closed: 2026-12-21
close_reason: "Merged as pull request 496: footer numbers name their scope, Start buttons are named, N stalled opens the List. Captures matched the approved pictures; gate passed at 44e508bc. Reaches the installed window with the install after docket-e7x.3."
stage: "end"
---

## For you
Build the approved footer spec (docs/specs/footer-scope.md on spec/docket-xg4.21-footer, approved in docket-q-da1e52b716976fa7): '7 running in all projects', 'Limit for all projects: 10', the repo share as 'docket: 2 of 3'; 'Global coordinator · Live' with the terminal address in the tip; 'Start epic coordinator' and 'Start global coordinator'; 'N stalled' becomes a button that opens List filtered to Stalled; at 658 the labels shorten with scope in the tip. Mockups first: the footer comes to the owner as pictures.

## Why now
Spec docket-xg4.21 approved.

## Touches
Footer capacity label, build-limit control, global and epic coordinator rows, the stalled chip.

## Leaves alone
How capacity, limits, coordinator state and stalled are computed; the limit menu's choices.

## How to check
The spec's acceptance checks: footer text at 658 and 1198; terminal ID only in the tip; stalled opens List with Stalled filtered; one row at 1198.

## Risk or cost
Small; footer only. Needs the Stalled filter from docket-xg4.24.

## Visual change
Yes

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg: the build found the footer counts Work approvals problems (Shell::stalled) while List Stalled is a different state, so the stalled button could open a list that disagrees with its number. Decision: build everything else now; final capture and gate wait for docket-xg4.37.2 (pull request 479) to reach main so count and destination agree.
