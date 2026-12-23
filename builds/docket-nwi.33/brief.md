# Brief: docket-nwi.33

## This build
- Ticket: docket-nwi.33
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.33-lapsed-launch on fix/docket-nwi.33-lapsed-launch
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.33-lapsed-launch
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-nwi.33/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A launch on a grant that lapsed after the coordinator read it is refused under the machine lock, in projects with and without collision enforcement, so docket can no longer be one build over the owner's limit this way.


## Read first
- `AGENTS.md`; `docket show docket-nwi.33` in `~/dev/utils/docket`.
- `crates/docket-core/src/slots/reading.rs` (grants, lapses, `ungranted` starts), the collision-enforced `slot redeem` / `slot launch-failed` path (`docket slot redeem --help`), and the repo skill `verify-collisions`.
- How `launch.py` (in `~/dev/utils/skills/skills/dispatch/scripts/`) starts a build on a grant: read only, to see which docket call it makes before opening the terminal.


## Tickets
docket-nwi.33

## Skills
- `tdd`: a CLI test that reads a grant, lets it lapse (time or a hold), gives the slot to other work, then tries the launch step: refused today only after the fact; after the fix refused at the step. One test without collision enforcement, one with.
- `verify-collisions` (redeem and launch-failed paths); `verify-before-claiming`.


## Decisions already made
- Close it with the existing redeem step: a launch consumes its grant under the machine lock, in every project, and a lapsed or reassigned grant is refused there. Do not add a second mechanism.
- If the launcher needs to call redeem in projects that do not call it today, say exactly what it must call in the report; changing `launch.py` belongs to the skills coordinator, not this build.
- The ticket names the formal check in `.agents/skills/verify-slots/` (docket-nwi.15). That work is not on `main` (it sits unreviewed on `wip/docket-nwi.15-slot-model`). Do not merge or copy it; in the report say which known-gap assertion should flip.


## Scope and boundaries
- `crates/docket-core/src/slots/`, `crates/docket-cli` slot commands and tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and should merge before your gate. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings touching slot code: docket-nwi.32 (self slot release), docket-nwi.37 (stopped-job rejoin), docket-nwi.34 (lapsed grants, waiting on a design pick), docket-p9m.19.9 (`collision_model.rs`). Others: docket-e7x.5, docket-nwi.35, docket-w5n, docket-xg4.42.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Both new tests pass and failed before the fix; `verify-collisions` passes with its pinned counts, or the report explains any count change.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.33 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.33 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.33 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.33-lapsed-launch. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
