---
id: docket-2ht.7
title: "Far tab shows both running revisions during an update"
type: feature
status: in_progress
priority: 2
parent: docket-2ht
blocked_by: ["docket-2ht.6"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: null
close_reason: null
---

## For you
Compare the actual running revisions on both machines. While different: "Here SHORT · NAME SHORT · Updating", or "Ready to relaunch", "Retrying: STAGE", "Waiting for reconnect", "Waiting for fork", "Waiting for hook update", "Automatic updates not enabled". A closed peer window shows its installed CLI revision; unreachable shows last-known data or "Version unknown". Clear the difference only after fresh agreement.

## Why now
Part of docket-2ht (owner Go 2026-12-17 via docket-q-6ac977c77ae0d7dc). Spec: docs/specs/bootstrap.md, decisions 5-7, merged in pull requests 303 and 317.

## Touches
The far tab's version line. Mockups first.

## Leaves alone
The update indicator's look (docket-iim, Pill picked); other parts of the epic.

## How to check
Captures of each phrase with made-up machines, before and after, both themes, 658 and 1198.

## Risk or cost
Runs new code automatically on other machines; keep every step reversible and verified.

## Visual change
Yes

## Notes
- 2026-12-18 user: 2026-12-18: restarted on pi anthropic/claude-haiku-5-5 in t2vm (owner switched builds from agy after the quota).
