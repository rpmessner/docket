---
id: docket-nwi.49
title: "Slot-granted notices arrive labelled as sent by whichever coordinator's read issued the grant"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-22
close_reason: "Merged in #526: slot-granted notices are sent by docket, not by whichever coordinator happens to read"
stage: "end"
---

## For you
A '[docket] Slot granted' notice always reads as coming from docket, never as if another repo's coordinator had sent it.

## Why now
2026-12-22, two cases:
- '[docket] Slot granted: docket-c9s.9, design round' reached the docket coordinator labelled from t5c8 (skills).
- '[docket] Slot granted: sk-xr6.82, build' reached the skills coordinator labelled from t5cj (foreman), which sent nothing.

The grants were real. A grant is made on whichever process reads slots (any coordinator's capacity read, or the window), and that process delivers the notice with hc send, so Herdr names the reader's terminal as the sender. Coordinators then question the notice, or think another session sent them an instruction.

## Touches
Where grant notices are delivered (the slot reader's notify path in docket-cli): send them as docket, from a sender identity that isn't the reading terminal (for example the window, or an hc send option without the caller's address), or deliver them through docket's own message channel.

## Leaves alone
When grants are made and what the notice says.

## How to check
- A grant made during another coordinator's read reaches its project's coordinator with docket as the sender, not the reading terminal.
- A test with the fake Herdr pins the sender.

## Risk or cost
Low to medium; depends on what Herdr offers for sender identity.

## Visual change
No
