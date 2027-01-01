---
id: docket-skc.7
title: "Replace Python install and consumer-contract wrappers (scripts/install.py, consumer_contract.py, mac/install.py)"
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
close_reason: "Docket PR #737 at b03186c542c2cae240512f1dd0e664350ad17ebb replaces the manual Python installers with native Cargo/CLI routes, preserves the consumer contract, and updates closeout. Focused tests passed on this head. Isolated Linux task installs passed on the reviewed feature head with the dotfiles compatibility branch; the companion PR remains open. Native macOS build/signing was not exercised."
---

## For you
Installing `docket` on Linux and macOS runs through `docket` / `cargo` directly instead of routing through Python wrapper scripts.

## Why now
`scripts/install.py` (35L), `scripts/consumer_contract.py` (84L), and `scripts/mac/install.py` (147L) sit as Python middleware between `cargo install` and `docket contract --json` (called from `dotfiles/Taskfile.dist.yml` and `scripts/mac/install.sh`). Moving the consumer-contract verification into `docket` itself (or a tiny shell step) eliminates another layer of Python glue around a Rust binary.

## Touches
- Move consumer-contract check logic into a `docket` CLI subcommand (e.g. `docket contract check`) or simplify install flow.
- Remove `scripts/install.py`, `scripts/consumer_contract.py`, `scripts/test_consumer_install.py`, and `scripts/mac/install.py` once callers (`dotfiles/Taskfile.dist.yml`, `scripts/mac/install.sh`) are updated.

## Leaves alone
- The consumer-contract JSON format (`~/.config/docket/consumer-contract/*.json`).
- Protected-file guard behavior in `dotfiles`.

## How to check
- `scripts/gate.sh` passes.
- `task docket:install` in `dotfiles` succeeds on Linux and macOS without invoking Python install scripts.

## Risk or cost
Medium; coordinate the caller update in `dotfiles/Taskfile.dist.yml` so installs keep checking consumer contracts.

## Visual change
No
