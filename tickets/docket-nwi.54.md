---
id: docket-nwi.54
title: "Consumer contract: list the grant ids and skipped stalled notes dispatch reads"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #568 as 512a43e7116fbec3f00d1ac7f6adbb02523f3e43"
stage: "end"
---

## For you
The launcher declaration from skills (sk-xr6.73) is accepted, so dispatch's reads of slot grant ids and skipped stalled notes are covered by docket's consumer contract.

## Why now
Skills coordinator t5c8, 2026-12-23. Since skills PR 339, dispatch reads a top-level `id` through `grant_identity(row)` on four outputs, and go-state.py's legacy fallback reads `id` and `reason` from dict entries of `stalled.skipped[]`. Docket already prints these (capacity granted rows carry `id`, e.g. 192162), but `crates/docket-core/src/consumer_contract.json` lists only the nested `admission.id`, and no `stalled.skipped[]` entry. Installed 7a422b75 refuses the launcher declaration until the contract lists them.

## Touches
`crates/docket-core/src/consumer_contract.json` `launcher_fields`:
- add `id` to `capacity.granted[]`, `capacity.launching[]`, `slot redeem.launch` and `slot redeem --self`;
- add `stalled.skipped[]`: `["id", "reason"]`.
Plus the contract tests that check each listed field is really printed.

## Leaves alone
Every other contract entry; the output itself (it already prints these, so confirm it in tests rather than adding fields).

## How to check
- The contract tests in `crates/docket-cli/tests/slots.rs` and `stalled.rs` find `id` on all four outputs and `id` and `reason` on a dict entry of `stalled.skipped[]`. If an output doesn't print one, stop and say so: that's a different change.
- The v1 rule test (no released field removed) still passes.

## Risk or cost
Small: additive contract entries.

## Visual change
No

## Notes
- 2026-12-23 user: 2026-12-23 coordinator t5cg: scope narrowed. stalled.skipped[] is printed as strings (stalled.rs Vec<&str>); per-ticket id lives in stalled.skipped_builds[]. Ship only the four top-level slot ids; skills asked to drop its stalled.skipped[] declaration.
