---
id: docket-c9s.6
title: "Work approvals: show where an unapproved ticket would enter the build line"
type: feature
status: closed
priority: 2
parent: docket-c9s
blocked_by: ["docket-c9s.3"]
related: []
supersedes: []
discovered_from: docket-c9s.3
labels: ["design"]
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #578 as ecb82b864d101e8b68c28addab264d9361ee97ce"
stage: "end"
---

## For you
On a Work approvals row for a ticket you haven't approved yet, the Queue line can say where it would enter the build line if you approved it now, not only how many are waiting and free.

## Why now
2026-12-22, from docket-c9s.3's build: the owner asked for the queue effect on each row. Today the row can show only the current line (N waiting · M free) for an unapproved ticket, because there is no read-only admission preview.

## Touches
A read-only admission preview in the slot reader (rank a hypothetical approval without writing anything), and the Work approvals Queue line.

## Leaves alone
Ranking and admission themselves; the slot journal (a preview never writes or reserves).

## How to check
- A preview for an unapproved ticket names the place it would take, and matches the place it actually gets when approved with nothing else changing.
- The preview never appears as a reservation and writes nothing.

## Risk or cost
Medium: it must share the real ranking code so it can't drift.

## Visual change
Yes

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: owner picked Separate hint (docket-q-51cf7aa76330f6bc), as recommended: today's counts stay on the Queue line, with a muted 'If approved now: …' line under them (slot available / #N in line / still blocked). Per the round: run the real eligibility and ranking on an in-memory hypothetical approval against the same settled snapshot, discard all simulated effects, and show the counts only when evidence is missing. Avoid the quadratic ahead lists in a row-only projection, and measure before enabling on every row and poll. Check: the preview equals a real approval's place on unchanged inputs, and making it changes neither the journal nor the grants. Blocked on docket-c9s.3.
