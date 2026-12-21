---
id: docket-pp0
title: "Herdr snapshot: skip other machines' terminals on the integration branch too"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 270 at b483e02; gated alone and combined with 269 and 271; 267's test and a stopped-build regression pass."
---

## For you

Bring the fix from pull request 267 (opened against main) to the integration branch your window runs. The same loop is there: `crates/docket-core/src/herdr.rs` queries every terminal `hc ls` lists, including another machine's, inside a 250 ms budget, and a peer's global coordinator can count as coverage here. On 2026-12-17 this machine's Herdr listed 3 terminals from another machine out of 18, so docket here can report Herdr as unavailable for the same reason. Port the filter and its test, not a new design.

## How to check

The test from 267 (`remote_terminals_are_never_queried_or_counted_as_global_coverage`) passes on the integration branch, and fails without the filter. Addresses with a machine name are neither queried nor counted.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
