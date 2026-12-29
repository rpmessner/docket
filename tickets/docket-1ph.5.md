---
id: docket-1ph.5
title: "Phone inbox: answer questions and finish steps from the phone"
type: feature
status: closed
priority: 2
parent: docket-1ph
blocked_by: ["docket-1ph.2","docket-1ph.3","docket-1ph.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-24
close_reason: "merged #590 as 516188591a10d8e2d68710660ac005a625e655b3"
stage: "end"
---

## For you
In the verified owner-only setup, answer a question or mark a step done or cannot-do from Herdr on your phone.

## Why now
Phone inbox spec, decision 4.

## Touches
Writes in the phone inbox: confirm, text, single and multi choice answers (with the text alternative where allowed); Done with an optional result; Cannot do with a required reason. Each goes through a separate review and send action, and uses the shared owner operations at the exact revision or snapshot you saw.

## Leaves alone
Pictured design questions (desktop only), research reviews, Approve, and running a step's commands.

## How to check
In the verified setup: answer once and complete a step with a result, and the desktop shows the same after refresh; repeat with Cannot do and its reason. A concurrent desktop change wins through the stale-record checks. With an unavailable notice recipient, exactly one record changes and the screen says saved, not delivered. Compose text with action words or newlines submits nothing until the separate confirmation. With the boundary unproved, every write shows 'Owner access required' and never calls an owner writer. Accepted after your phone walkthrough with test data.

## Risk or cost
Medium: owner writes from a second surface.

## Visual change
No

## Details
Interfaces: consumes the owner-boundary check (docket-1ph.2) and the shared owner operations (docket-1ph.3); adds to the review and saving states of the read-only inbox (docket-1ph.4).
