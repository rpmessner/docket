---
id: docket-b1n
title: "A Go wake-up that times out is retried, and a delivered one clears the warning"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Sends wait out a draft in the coordinator terminal (75 s), refused sends retry, unclear ones are marked uncertain and clear; reproduced before and after; gate passes."
---

Owner saw 'Could not send Go marks for docket. Check the coordinator.' on 2026-12-13. Event log: wake_failed, reason 'hc timed out', twice (ids docket-dnc.37.14 and docket-dnc.37.13). The coordinator (t1) was live and working; it was inside a long tool call, so the send did not complete within the window's timeout. Nothing was wrong with the coordinator and nothing retried, so the warning stays until restart and the wake-up is lost.

## Acceptance
- [ ] Reproduce first: a coordinator terminal that is live but busy for longer than the timeout.
- [ ] A timed-out or failed wake-up is retried with backoff while the coordinator resolves and the ticket is still approved and ready; it is sent at most once successfully.
- [ ] The warning appears only after retries are exhausted or when no coordinator resolves, says what the owner can do, and clears when a later send succeeds.
- [ ] Check whether the send needs to wait for the turn at all (queue the message and return) rather than time out.
- [ ] Same treatment for answer and pull request notices, or a stated reason they differ.
