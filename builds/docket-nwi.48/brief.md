# Brief: docket-nwi.48

## This build
- Ticket: docket-nwi.48
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.48-warn-daily on fix/docket-nwi.48-warn-daily
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.48-warn-daily
- Base: 789724f366defaddba99ff5bf38ef57c21681bc4
- Report: ~/dev/utils/docket/builds/docket-nwi.48/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-nwi.48. The consumer-contract warning (`warning: dispatch launcher declares no version; Docket needs consumer contract version 1 …`) prints on every docket command. Warn once per day per consumer and per problem (missing or wrong version), and still say exactly what to update.


## Read first
- `AGENTS.md`; `docket show docket-nwi.48` in `~/dev/utils/docket`.
- `crates/docket-cli/src/consumer_contract.rs` (the warning) and its tests. Find where docket keeps small per-user state in its data folder (for example `~/.local/share/docket/checkins.json` with its lock), and use the same kind of locked stamp file.


## Tickets
docket-nwi.48

## Skills
- `tdd` at the CLI seam with a temporary HOME or data directory: two calls on the same day, one warning; the next day, warns again.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Rate-limit by day, keyed by consumer and declared state. A changed declaration (missing, then a wrong version) warns at once.
- Behaviour, version numbers and the declaration format don't change otherwise.
- Never fail a command because the stamp file can't be read or written: warn as today in that case.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main` (789724f3). The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-p9m.19.13 and docket-p9m.19.14 (slots and collisions), docket-mrx (window), nwi.36 and nwi.38 (gating). None touch `consumer_contract.rs` as far as I know.
- Protected files (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) need owner approval: ask first. If a `scripts/` test pins the warning text, ask before editing it.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Red then green tests for:
  - once a day;
  - warning again the next day;
  - a changed declaration warning at once;
  - an unwritable stamp falling back to warning.
- Gate, run from the main checkout with `closeout.py gate`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Small: one area. Report sent as `[docket-nwi.48 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.48 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.48-warn-daily. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
