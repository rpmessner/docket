# Brief: docket-nwi.41

## This build
- Ticket: docket-nwi.41
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.41-slot-waits on feat/docket-nwi.41-slot-waits
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.41-slot-waits
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-nwi.41/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
`docket stalled --json` names the job kind of each ticket waiting for a slot, in an optional top-level `slot_waits` array of `{ticket, job}`, so the skills stop check can tell a reviewed build waiting for its fix round without a second, slow `docket capacity --json` read.


## Read first
- `AGENTS.md`; `docket show docket-nwi.41` in `~/dev/utils/docket`.
- `docket stalled` in `crates/docket-cli` and the standings snapshot it reads (`crates/docket-core/src/slots/`); the job kind wire values (`new`, `design_round`, `fix_round`, `resume`, `step_up`, `after_pick`, `self`).


## Tickets
docket-nwi.41

## Skills
- `tdd`: CLI tests: a ticket waiting for a fix round appears in `slot_waits` with job `fix_round`; a granted or running ticket does not appear; with nothing waiting the key is absent; the command reads the standings once and makes no second capacity read.
- `verify-before-claiming`.


## Decisions already made
- Additive only: an optional top-level field, omitted when empty, taken from the standings snapshot the command already reads, with the existing job kind wire values. Waiting tickets only.
- Slot rules, ranking and `docket capacity --json` do not change. The skills-side reader adopts the field afterwards; do not edit the skills repo.
- The field joins docket-nwi.35's consumer contract (not merged yet). Do not edit that contract here; in the report, give the exact line to add to it.


## Scope and boundaries
- `docket stalled` output and its tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and should merge before your gate. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings touching slot code: docket-nwi.33 (lapsed launch), docket-nwi.36 (questions and the slot line). Others: docket-1ph.10, docket-1ph.11, docket-c9s.3, docket-c9s.4, docket-xg4.42.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new tests pass and failed before the change.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.41 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.41 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.41 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.41-slot-waits. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
