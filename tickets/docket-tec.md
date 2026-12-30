---
id: docket-tec
title: "Remove the machine tabs and the pairing button"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["docket-wt0"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #696"
---

## For you
Docket shows this machine only. The Pairing button, the Local and other-machine tabs, and everything that opened another machine's tickets are gone.

## Why now
The Pairing button never worked: its own code says "Pairing exchange is not available yet (docket-6sw)". The machine tabs take a row of the window and have to be redrawn with every screen change.

## Touches
- The window: the machine tabs, the pairing sheet, and "Pair windows" on pull request cards
- `docket ui --machine`

## Leaves alone
- Docket running on a Mac as its own app with its own tickets
- Herdr's own machine list, terminals on other machines, and messages between coordinators
- Steps that say which machine to do them on

## How to check
1. Open docket: no Pairing button and no machine tabs, at small and large sizes.
2. The count of what needs you is still visible, for this machine.
3. A window last left on another machine's tab opens normally on this one.
4. Questions, steps and pull requests can still be answered and approved here.

## Risk or cost
Medium. It removes working read-only views of other machines as well as the parts that never worked. Git keeps the code.

## Visual change
Specified
> let's just get rid of the whole remote thing for now since it doesn't really work

## Details
Window code is in `crates/docket-window/src/machines*` and `pairing*`. The Local count lives in `machines/view.rs` and docket-wt0 is changing it now, so build after docket-wt0 merges. Deleting the code underneath is the next ticket.

## Notes
