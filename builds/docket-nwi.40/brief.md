# Brief: docket-nwi.40

## This build
- Ticket: docket-nwi.40
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.40-abandon-instruction on feat/docket-nwi.40-abandon-instruction
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.40-abandon-instruction
- Base: 55b1b39a69c76835d2183edd9acc6d1a406de80d
- Report: ~/dev/utils/docket/builds/docket-nwi.40/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The owner's decision to abandon a build is recorded as a typed instruction before anything is retired, so a runner has a trusted fact to act on and can refuse one that is stale or already handled.


## Read first
- `AGENTS.md`; `docket show docket-nwi.40` in `~/dev/utils/docket`.
- How owner instructions are written and read today: the instruction notes on tickets (`[instruction <12 hex>] …`), the stop kind, `pending_instructions` and outcome states in docket's JSON, and their code and tests. The abandonment is a new kind beside stop, not a new mechanism.
- The existing after-the-fact abandonment receipt in `crates/docket-core/src/doc/loop_record.rs`: it stays; it cannot authorize a retirement.
- The asker's reasoning, read only: `~/dev/utils/skills/builds/sk-xr6.59/report.md`, "Left for Docket". Change nothing in the skills repo.


## Tickets
docket-nwi.40

## Skills
- `tdd` at the CLI seam, one failing test first per line under Done when.
- `principles` → state-machine-skeleton: instruction kinds and their outcome transitions are a declared table; add the kind there.
- `verify-before-claiming`.


## Decisions already made
- The instruction carries: its unique id, the ticket, the identity of the build it applies to (use what the loop record already uses to name a build and cannot be shared by a later one; say in the report what you chose and why it is unique), and the owner's reason.
- Only the owner role can write it, through the same path owner chat uses for other instructions.
- The reader exposes kind, ticket, build identity, reason and outcome state in JSON. It reports an instruction as stale when the ticket's current build identity differs, and as handled once an outcome says so. Docket does not retire anything itself.
- Refused, with a message saying why: a ticket with no build; an id recorded twice; an outcome written twice.
- Nothing in the window. If you find the window lists instructions and needs a label for this kind, stop and tell me.


## Scope and boundaries
- `crates/docket-core` and `crates/docket-cli` instruction code and tests; CLI help and README lines that list instruction kinds.
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- The runner and dispatch scripts are the skills repo's; say in the report exactly which JSON fields they should read.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (55b1b39a). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, wrap long test runs in `timeout 600`.
- Running siblings: docket-nwi.35 (adds a consumer contract listing JSON fields consumers read; new fields you add may need a row there, say so in the report), docket-ys4 (park record in docket-core), docket-nwi.30 (slot ranks).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests pass for: an abandonment for a ticket with a live build is recorded with the build's identity and reads as pending with its kind; the same id cannot be recorded twice or handled twice; after the build is replaced, the old instruction reads as stale; a ticket with no build is refused; a non-owner role is refused.
- Final gate from the main checkout's root (a timeout spent entirely in the gate queue is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.40 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-nwi.40 report] PATH`, with the exact JSON shapes and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.40 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.40-abandon-instruction. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
