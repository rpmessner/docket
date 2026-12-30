---
id: docket-boo.18
title: "Copy number tooltip draws over the next Home lane"
type: bug
status: closed
priority: 2
parent: docket-boo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #687: Copy number tooltip stays inside its Home lane"
---

## For you
Hovering a ticket number on a Home card shows "Copy number" on top of the cards around it, not under them.

## Why now
docket-boo.10's pictures show the tooltip drawn under the next lane: part of the "Finishing up" heading shows through it. Main 69088bbd does the same at the same hover (builds/docket-boo.10/evidence/status-before-copy-hover.png).

## Touches
- How the Copy number tooltip is layered on Home cards

## Leaves alone
- What the tooltip says and when it appears

## How to check
Hover the ticket number on the right-most card of a lane next to another lane. The whole tooltip is readable and nothing from the next lane shows through.

## Risk or cost
Small.

## Visual change
Yes

## Details
Seen in #682's extras (main copy hover).

## Pictures
- https://github.com/rpmessner/docket/blob/a49c8f7cdc64322dec1caf236ca8418675c07f69/docket-boo.10/extras/build-before-copy-hover.png?raw=true

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
