---
id: docket-4kb.24
title: "Board: a row grows when the pointer is over it, so the page jumps"
type: bug
status: closed
priority: 0
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-16
close_reason: "Merged as pull request 251 at 8533c85; combined gate exited 0; row bounds identical at rest, hover and focus for seven row kinds at 658 and 1198."
---

## For you

Moving the pointer over a row on the Board (or any list) never changes its size: the outline and the copy-number button appear without anything below moving.

## Why now

On 2026-12-15, after pull request 247 was installed, you sent two captures of the Board epic row and wrote: "if you look here, the outline is taking up space, so the page reflows when an element gets outlined". Measured from your captures: the row is about 75 px tall at rest and about 89 px under the pointer, and the ticket number line moves down about 8 px.

## Touches

A lead from the code, not yet reproduced: the outline itself is a 1 px border that is always there (drawn in the background colour until hover), so it should not take space. What appears on hover is the copy-number button beside the number (`crates/docket-window/src/number.rs`, changed in pull request 247 to the kit icon button), which is taller than the line of text it sits on. `overview.rs` (the epic tile) and `board.rs` (cards) both use it.

## Leaves alone

What the outline and the copy button look like.

## How to check

First reproduce it: a window test that measures a row at rest and under the pointer and fails on the current tip. Then fix so the bounds are identical at rest, on hover and with keyboard focus, for every row that shows the copy button or an outline: Board epic rows (active and finished), Board cards, Backlog rows, Work approvals rows, Timeline rows, List rows, at 658 and 1198. The test covers all of them, so the next hover control cannot bring this back.

## Risk or cost

Small. Reserving the button height may make every row a little taller at rest; if so, fit the button to the line instead and say which was chosen.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
