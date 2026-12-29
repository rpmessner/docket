# Brief: docket-nwi.36

## This build
- Ticket: docket-nwi.36
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.36-question-line on fix/docket-nwi.36-question-line
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.36-question-line
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-nwi.36/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A question on a ticket waiting for its design round no longer takes it out of the slot line, unless the question is the design pick itself; and `docket ready --go` says why a design ticket is out of the line when it is.


## Read first
- `AGENTS.md`; `docket show docket-nwi.36` in `~/dev/utils/docket` (cause: `design_round` in `crates/docket-cli/src/output.rs` requires that no question of any kind is open, where decision 20 means only the design pick).
- How slot reading decides a ticket joins as a design round (`crates/docket-core/src/slots/reading.rs`, `open.joins`, `open.jobs`).


## Tickets
docket-nwi.36

## Skills
- `tdd`: tests in the slot reading for both cases: a `--kind choice` or `--kind confirm` question keeps a waiting design ticket at its place in `docket capacity --json` and `docket ready --go` still says it waits for a slot; a `--kind design` question takes it out of the line and withdrawing it puts it back. Each fails before the fix where it should.
- `verify-before-claiming`.


## Decisions already made
- Narrow the rule to an open design question. Nothing else about when a design round joins changes.
- `docket ready --go` gives the reason in plain words when a design ticket is out of the line because its pick is pending.


## Scope and boundaries
- `crates/docket-cli/src/output.rs`, slot reading in `crates/docket-core/src/slots/`, and tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- The `ready --go` JSON is in docket-nwi.35's consumer contract (`ready --go` fields: hold, id, labels, pickup, stale_claim, status, title, why). Do not rename or remove a field or pickup value; adding wording to an existing `why` is fine.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and should merge before your gate. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings touching slot code: docket-nwi.32 (self slot release), docket-nwi.33 (lapsed launch), docket-nwi.37 (stopped-job rejoin, finished). Others: docket-e7x.5, docket-1ph.10, docket-1ph.11, docket-c9s.3, docket-c9s.4, docket-xg4.42.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new tests pass and failed before the fix; `cargo test -p docket-cli` slot and ready tests pass.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.36 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.36 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.36 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.36-question-line. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
