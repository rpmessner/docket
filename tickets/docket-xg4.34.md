---
id: docket-xg4.34
title: "Window footer cuts off Herdr and slot status at narrow widths"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 441."
stage: "end"
---

## For you
At narrow window widths the footer's status texts read in full instead of being cut off mid-word.

## Why now
Seen in docket-xsb's 658-wide captures: the footer shows 'Herdr off…' and 'Running: unknown · Approved work waits…', cut mid-word, while the Check-ins and build-limit controls keep their full width.

## Touches
The window footer's layout at narrow widths: which items shorten, wrap or drop first, and the short forms they use.

## Leaves alone
The footer's wording at wide widths; what each item means.

## How to check
Captures at 658 and 1198 in light and dark: no footer text is cut mid-word; Herdr's state and the slot status stay readable.

## Risk or cost
Small, visual.

## Visual change
Yes

## Notes
