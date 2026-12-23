# Brief: docket-nwi.49

## This build
- Ticket: docket-nwi.49
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.49-notice-sender on fix/docket-nwi.49-notice-sender
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.49-notice-sender
- Base: 58aa75d77bb3a2227f2b6c9503b8d426cc1a286f
- Report: ~/dev/utils/docket/builds/docket-nwi.49/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-nwi.49. A `[docket] Slot granted: …` notice must arrive labelled as coming from docket, not from whichever coordinator's terminal happened to read slots when the grant was made. Today, for example, `[docket] Slot granted: docket-nwi.49, build` itself reached the docket coordinator labelled from the foreman coordinator's terminal.


## Read first
- `AGENTS.md`; `docket show docket-nwi.49` in `~/dev/utils/docket`.
- The notify path in the slot reader (`crates/docket-cli/src/slots.rs`: the `notify` closure, and where grant notices are built and sent), and how docket calls Herdr to deliver messages (`rg -n 'hc|send' crates/docket-platform/src/herdr*`).
- `hc --help` and `hc send --help` on this machine. Find what Herdr offers for the sender's identity: an option to send without the caller's address, a system sender, or another channel. Probe it with a scratch terminal before relying on it.


## Tickets
docket-nwi.49

## Skills
- `tdd` at the CLI seam with the fake Herdr: a grant made during a read from another project's coordinator terminal is delivered with docket's sender, not the reading terminal.
- `diagnosing-bugs` to confirm the cause first (reproduce with the fake Herdr). `code-review`, `verify-before-claiming`.


## Decisions already made
- The notice text and when grants are made don't change.
- If Herdr has no way to send as anyone but the caller, stop and tell me what it offers before choosing a workaround. Don't build an elaborate relay without asking.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main`. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-p9m.19.13 to p9m.19.16 (slots and collisions: keep edits to `slots.rs` small and local), docket-nwi.48 (contract warning).
- Never send real hc messages to live coordinators while testing: use the fake Herdr or a scratch terminal you start and stop yourself.
- Protected files (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) need owner approval: ask first.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Red then green test for the sender, at the CLI seam with the fake Herdr.
- Gate, run from the main checkout with `closeout.py gate`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Report sent as `[docket-nwi.49 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.49 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.49-notice-sender. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
