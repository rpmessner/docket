---
id: docket-cfm
title: "Three tests fail under heavy machine load"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-26
close_reason: "Three load-sensitive tests now wait on conditions, and gate-lock inspection finds an orphaned holder on btrfs via fdinfo lock ids; merged in #620"
stage: "end"
---

## For you
Gates stop failing on tests that depend on short sleeps or lock timing when several builds run at once, so a clean change doesn't need two or three gate runs.

## Why now
On 2026-12-26, with load average 36-48 and five builds running, gates failed on tests that the changes didn't touch. Each passed on a rerun:
- `gate_locks::tests::live_orphaned_holder_is_resolved_via_proc_fd` (crates/docket-platform/src/gate_locks.rs:1254; it sleeps 100 ms and 150 ms and expects flock to be waiting by then). Failed in docket-ivk's publish.
- `slots::window::tests::raising_the_limit_grants_the_waiting_ticket_on_the_next_poll`: 'another docket process held the slot lock too long'. Failed in docket-ivk gate run 1 (builds/docket-ivk/gate-fail-1.log).
- `input_tests::mermaid::the_design_pack_draws_its_state_charts_and_actor_sequence`. Failed in docket-std (builds/docket-std/gate-fail-2.log).

## How to check
Each test waits on the condition it needs (poll with a deadline, or a sync point), not a fixed sleep or a short lock timeout, and passes 20 runs in a row under `stress` or a parallel full gate.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
