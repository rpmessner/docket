---
id: docket-2ht.7
title: "Far tab shows both running revisions during an update"
type: feature
status: closed
priority: 2
parent: docket-2ht
blocked_by: ["docket-2ht.6"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 367."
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
- 2026-12-18 user: Issue-chat 2026-12-18: owner cannot approve or send back PR 367 at head c2c6a24e (card: "Design evidence could not be verified", both buttons disabled). Cause: the body has 20 images; the six not-pictured captures come first, so pictures 17-20 (before/after for waiting-hook-1198-dark and waiting-reconnect-658-dark) fall outside the 16-picture viewer (images::COUNT=16). The files exist on pr-assets 82a1f5d3. Records fix for the coordinator: put the 14 required before/after pictures within the first 16 (e.g. move the not-pictured section below the table or link those six instead of embedding). Gaps: docket pull check-body passed this body; the window disables Send back for pr-assets picture failures (decision.rs: only local Missing/Replace becomes MissingEvidence, others stay Checking), so the owner has no action.
