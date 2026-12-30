---
id: docket-fn8
title: "Decide how docket differs per machine: settings, extension points, or a plugin system like Herdr's"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-lqi"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-29
close_reason: "stale"
---

## For you
A written answer, with your decisions in it, to "how does docket behave differently on work_mac without forking it": which differences are settings, which are small extension points, and whether docket needs a plugin system like Herdr's at all. Nothing is built from this ticket.

## Why now
Owner, 2026-12-14: "I'm wondering if we should design a plugin system like herdr has for when we move into my work mac and start wanting that implementation to behave differently". The Mac slices are landing and the first real use on work_mac is close; deciding the shape before the first work-specific change avoids one-off conditionals in the code.

## Touches
- A spec, `docs/specs/extension.md`: the list of things expected to differ per machine or per workplace (gathered from the owner by questions, one at a time), each sorted into: already a setting; should become a setting; needs an extension point; should not be changeable
- A comparison of three shapes with their costs: settings only; declared extension points that run external commands (like git hooks) with data in and data out; an embedded script runtime with a component kit, as Herdr has (Herdr's mods are JavaScript run inside the app)
- A recommendation and a slice list

## Leaves alone
- All code. No extension mechanism is added by this ticket
- The approval path: whatever the answer, nothing a plugin or hook does may write an approval record, answer a question as the owner or grant Go; the spec says how each shape guarantees that
- Private details: the spec names the work machine only as work_mac and describes needs in general terms (docket's repository is public)

## How to check
The spec lists each expected difference with the owner's answer on it, shows the same two or three real examples expressed in each of the three shapes, and ends with one recommendation he can accept or redirect.

## Risk or cost
A plugin system is a long-term public surface: every extension point has to stay stable, be documented and be tested on both systems, and code loaded from a settings folder runs with the owner's rights next to his approvals. Designing it before the concrete needs are known risks building the wrong surface; that is why this ticket starts from the list of needs.

## Visual change
No

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Owner 2026-12-14: 'maybe a bit premature, but worth keeping on the backburner when we start to get divergences'. Stays in Backlog; bring it up when the first real work_mac divergence appears, and record each divergence here as it is found.
- 2026-12-15 owner: Backlog
