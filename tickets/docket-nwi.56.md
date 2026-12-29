---
id: docket-nwi.56
title: "docket slot ask on a ticket that already holds the grant should say so and when it expires"
type: bug
status: closed
priority: 3
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #574 as 0c63153ec552d2f0c5e6023de4103b3eee8cd9f8"
stage: "end"
---

## For you
When a coordinator asks for a finishing slot its ticket already holds, docket says the slot is already granted, for which job, and when the grant expires, instead of only "Try: docket slot ask --help".

## Why now
Mac docket session mac/t28, 2026-12-23, from a project coordinator on a2926043 (not reproduced): `docket slot ask <ticket> after_pick` on a ticket that already held a live after_pick grant printed only "Try: docket slot ask --help". The coordinator could not tell whether the ask failed or was redundant.

## Touches
The `docket slot ask` refusal for an existing live grant (or waiting ask) in the slot CLI.

## Leaves alone
Grant rules and expiry.

## How to check
- A CLI test: ask after_pick twice; the second exits with a message naming the live grant, its job and its expiry time.
- The same for an ask that is already waiting: it says it is already queued.

## Risk or cost
Small: an error message.

## Visual change
No
