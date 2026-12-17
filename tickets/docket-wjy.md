---
id: docket-wjy
title: "Step results to an exited terminal fail and pile up in Your steps"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 331."
---

## For you
When you finish a step and the terminal that asked for it has since exited, the result goes to that project's current coordinator instead of failing. If a result still can't be delivered, you can resend or clear the "Done, Failed" line in Your steps instead of watching them pile up.

## Why now
Reported from the work_mac owner chat on 2026-12-17 (at 1f3b796e): five "Done, Failed" lines are stuck in Your steps. The result notice goes only to the recorded asked_by terminal, so a replacement coordinator for the same repo never receives it, and there is no resend or dismiss.

## Touches
Step result delivery: when the asked_by terminal is gone (exited, or replaced by the repo's coordinator per routing), deliver to the repo's current coordinator, at most once, recording where it went. In Your steps, a failed delivery line gets Resend and Clear. Uses the existing notice routing and receipt styling.

## Leaves alone
Question answer delivery, notice routing rules for other notices, and step creation.

## How to check
- In a scratch store with a fake hc: a step asked by t1 is completed after t1 exits and t2 is the repo's coordinator; t2 receives the result once and the line reads delivered.
- With no coordinator reachable, the line reads failed with Resend and Clear; Resend delivers once a coordinator is up; Clear removes the line without changing the step.
- The five stuck lines on work_mac clear or resend after an install (owner OK through the Mac routine).

## Risk or cost
A result reaching a different terminal than the asker must still be at most once. Medium. The Resend and Clear controls change Your steps, so mockups come first.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: 2026-12-17 design round finding: on 1f3b796e step results already route via a fresh Herdr snapshot to the live coordinator (initiative, then repo), not asked_by; a fake-hc test delivered once to the replacement t42. work_mac's 'Done, Failed' pile-up is likely the slow Herdr reads (docket-lqi.25) making every route lookup fail. The build still adds a recorded destination, at-most-once claim per step shared across senders, Resend/Clear on failed receipts, and coordination with docket-f0l's receipt store. Old window-only failed lines may not survive an install.
