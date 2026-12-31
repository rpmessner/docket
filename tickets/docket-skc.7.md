---
id: docket-skc.7
title: "Replace Python install and consumer-contract wrappers (scripts/install.py, consumer_contract.py, mac/install.py)"
type: chore
status: open
priority: 2
parent: docket-skc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: null
close_reason: null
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
