---
id: docket-skc.1
title: "Remove inline Python runpy call to deleted model_fallback.py in catalog.rs"
type: bug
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
close_reason: "PR #727 at unchanged head 3ee77d685. Retrying the full gate after the other queued runs cleared; the preceding attempt spent five minutes waiting for a gate slot."
---

## For you
Model discovery in `docket-core` stops trying to run inline Python against a deleted `model_fallback.py` script, restores `agy`/`codex` guard discovery, and puts Pi (`gpt-6.2-sol`) ahead of Claude in the fallback order.

## Why now
`crates/docket-core/src/settings/model_defaults/catalog.rs` looks up `~/.agents/skills/dispatch/scripts/model_fallback.py` (deleted in `skills`) and shells out to `python3 -IB -c "import runpy..."`. Because `skills.canonicalize()` fails, `pi/house-guard` discovery silently returns `None`, disabling `agy` and `codex` build model discovery and falling back to Claude-first `BUILD_FALLBACK`.

## Touches
- `crates/docket-core/src/settings/model_defaults/catalog.rs`: remove `FACTORY_ORDER`, the `python3` probe, and the `model_fallback.py` lookup; locate `pi/house-guard` via the `dispatch` skill directory (like `owner_chat.rs`); put Pi (`SOL`) ahead of Claude in `BUILD_FALLBACK`.
- Unit tests for `Catalog::discover` and fallback ordering.

## Leaves alone
- `docket model-defaults` CLI interface and saved config format.
- `pi/house-guard` scripts in `skills`.

## How to check
- `scripts/gate.sh` passes.
- `rg "model_fallback|FACTORY_ORDER|python3" crates/docket-core/src/settings/model_defaults/` returns no hits.
- `docket model-defaults show --json` lists available models with Pi first.

## Risk or cost
Low; removes dead Python glue and fixes a silent discovery regression.

## Visual change
No
