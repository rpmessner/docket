# Brief: docket-jh1

## This build
- Ticket: docket-jh1
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-jh1-sendback-contact on fix/docket-jh1-sendback-contact
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-jh1-sendback-contact
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-jh1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
When the owner sends a pull request back from the window, the repo's live coordinator gets the notice and the card reads "sent to <name>", instead of "Sent back · no coordinator to tell". With two candidates on different machines, the card names the conflict instead.


## Read first
- `AGENTS.md`; `docket show docket-jh1` in `~/dev/utils/docket` (the skills pull request 298 case at 2026-12-21 19:13Z: delivery `local` although the skills coordinator was live locally; a second skills coordinator was live on the Mac).
- `deliver_approval_notice` in `crates/docket-window/src/pulls.rs` and coordinator route resolution in `crates/docket-core/src/coordinator.rs`; how the `watch` list in docket's config affects contacts.


## Tickets
docket-jh1

## Skills
- `diagnosing-bugs` first: reproduce with a fake Herdr roster that has one local coordinator for the repo (and then a second on another machine) and find which condition returns no contact. Then `tdd`: a test for the one-local case (notice delivered, card text names it) and one for the two-machine case (card names the conflict). Each fails first.
- `verify-before-claiming`.


## Decisions already made
- Approve and its merge guard do not change.
- A local coordinator whose checkout matches the repo wins over one on another machine; only when nothing decides between them does the card name the conflict.
- Do not copy host names, user names or paths from the owner's other machine into code, tests, commits or the report; use made-up ones.


## Scope and boundaries
- The send-back contact choice in docket-core and the window's send-back path, and tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and is about to publish. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-mrx (coordinator controls pictures round), docket-vra, docket-raf, docket-nwi.43, docket-e7x.6.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Both new tests pass and failed before the fix.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-jh1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-jh1 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-jh1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-jh1-sendback-contact. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
