---
id: docket-nwi.51
title: "Gate checks take up to 15 minutes of tests per run, and builds spend that time waiting"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #562 as 02aa47801a195ba42a616a0d5cf1fee4c2318020"
stage: "end"
---

## For you
A build's checks finish in minutes, not the better part of an hour, so builds stop spending most of their wall-clock time in `hc wait`. Each gate run records how long it queued for a gate slot and how long each step took, so the window and the coordinator can see where the time went.

## Why now
Owner, 2026-12-22, after seeing pi builds repeat `hc wait <gate> --timeout 480` many times: "wall-clock time isn't cheap". Measured from step lines in builds/*/gate*.log on the desktop: `cargo test --workspace` averages 695s (max 938s, 15 runs); clippy 24s (max 117s); every other step about 0-5s. The gate runs under `nice -n 19`, CARGO_BUILD_JOBS=3, RUST_TEST_THREADS=3, behind a few machine-wide gate slots (scripts/gate_slot.py) that open higher slots only at low load, so a gate can also queue before it starts; that queue time is not logged. Fix rounds rerun the full gate each time: docket-xg4.35 failed its gate five times before passing.

## Touches
scripts/gate.sh and scripts/gate_slot.py (log slot wait and total), the build's check loop in the brief/dispatch gate step (run the affected crate's tests before the full gate, so a fix round doesn't spend a full gate learning about one failure), and what makes `cargo test --workspace` take ~12 minutes (find whether it is compile, link, or the docket-window test binaries, per worktree with sccache; then cut it: shared target or prebuilt deps, splitting slow window tests, or test threads/jobs tuned to how many gates actually run).

## Leaves alone
What the gate checks (fmt, clippy, tests, deny, lint floor, guard text, script and mac tests all stay); gate ordering on a busy machine (docket-nwi.38); the build slot count.

## How to check
Before/after table from gate logs on the desktop with typical load: slot wait, per-step and total time for a median gate. A fix round for a single failing test gets its answer from the targeted run without waiting on a full gate. Target to be set from the first measurement; report it to the owner.

## Risk or cost
Medium. Sharing a target dir across worktrees can cause lock contention or stale artifacts; any speedup must not let a failing check pass.

## Visual change
No
