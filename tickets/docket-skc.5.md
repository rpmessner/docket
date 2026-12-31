---
id: docket-skc.5
title: "Remove dead closeout.py and flock matching from gate_locks.rs"
type: chore
status: closed
priority: 2
parent: docket-skc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: 2026-12-31
close_reason: "Retry PR #730 at the unchanged head with all nine scripts/gate.sh checks listed separately. The aggregate command hit the per-command timeout twice, first during linked-store parity and then during window tests."
---

## For you
Removes dead process-inspection code in `docket-platform` that still hunts for deleted Python `closeout.py` and `flock` commands.

## Why now
`crates/docket-platform/src/gate_locks.rs` (~1,350 lines) inspects `/proc` for `python3 closeout.py` and `flock /tmp/gate.lock`. `closeout.py` was deleted in `skills`, and `scripts/gate.sh` no longer uses `flock` (it uses `scripts/gate_slot.py`). Maintaining ~1,350 lines of dead Python/flock argv matching is wasted complexity.

## Touches
- `crates/docket-platform/src/gate_locks.rs`: remove `is_python_name`, `closeout.py`, and `flock` matching (or remove `gate_locks.rs` and its `stalled` hooks if no active gate lock uses it).
- Update callers in `crates/docket-core/src/herdr.rs`, `crates/docket-core/src/stalled.rs`, and `crates/docket-cli/src/stalled.rs`.

## Leaves alone
- Active `docket stalled` checks that do not depend on `closeout.py` or `flock`.

## How to check
- `scripts/gate.sh` passes.
- `rg "closeout\.py|is_python_name" crates/` returns no hits.

## Risk or cost
Low; removes dead matching for deleted scripts.

## Visual change
No
