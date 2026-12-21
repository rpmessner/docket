---
id: docket-39o
title: "docket ui state fails once the window's state passes 16 KB"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 477."
stage: "end"
---

## For you
`docket ui state` reads the running window again, however much is on screen.

## Why now
On 2026-12-20, after 15 pull requests merged into the work branch, `docket ui state` against the owner's window fails with 'missing or too long window message', at both dc42cf17 and 671c40a0. The window protocol reader takes at most 16384 bytes for a message line (docket-wire read), and the state reply is now longer. The coordinator's install step (docs/coordinator.md step 5) reads source_sha from it; install-receipt publish still works.

## Touches
How the window control protocol carries a large state reply (for example in the body, which write already supports, instead of the header line), and its readers.

## Leaves alone
Header size limits for requests, and what the state contains.

## How to check
A test with a window state larger than 16 KB: `docket ui state` returns it whole. Existing control tests pass. On the desktop, `docket ui state | jq .source_sha` works against the live window.

## Risk or cost
Small; it's the window control protocol, used by tests and the install step.

## Visual change
No

## Notes
- 2026-12-20 docket: Backlog: Created without an approved epic
- 2026-12-20 user: 2026-12-20 coordinator: now also blocks 'docket install-receipt publish SHA' (same 'missing or too long window message'). After installing 88e64ddc and relaunching, the receipt still reads generation 58 at 671c40a0, so the window's installed version is stale. Raised to P1.
