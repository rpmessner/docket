---
id: docket-qih
title: "Pull card disables Send back when pr-assets design pictures fail"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-2ht.7","docket-qug"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 383."
kind: break_fix
stage: "close-out"
---

## For you
When a design picture on a pull request card fails on pr-assets (for example "Outside the picture viewer" or a download failure), the card disables both Approve and Send back and says "Design evidence could not be verified", so you can do nothing about it. On pull request 367 you could only open the chat. A failure that only you can't fix should leave Send back available, so the coordinator is asked to fix it. Today only failures of locally stored pictures (Missing or Replace) become MissingEvidence, which offers Send back; pr-assets failures stay in Checking (crates/docket-window/src/pulls/decision.rs). Pictures still loading or retrying stay as they are.

## How to check
In the window tests, a pr-assets card with an "Outside the picture viewer" picture shows Send back enabled and Approve disabled, and clicking Send back records a request for a fix. A card with a picture still loading keeps "Loading…" and no Send back.

## Visual change
No

## Notes
- Owner request in issue chat for docket-2ht.7, 2026-12-18: "yes file tickets so we can update the PR so we can approve and so that this is less likely to happen in future"
- 2026-12-18 docket: Backlog: Created without an approved epic
