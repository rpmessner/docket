# Brief: docket-raf

## This build
- Ticket: docket-raf
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-raf-step-precondition on fix/docket-raf-step-precondition
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-raf-step-precondition
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-raf/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
`docket step create` refuses a step whose instruction asks the owner to update or install something first while the step carries nothing to run, with the refusal text in the ticket, so a precondition is given as its own action with its command.


## Read first
- `AGENTS.md`; `docket show docket-raf` in `~/dev/utils/docket` (the blocked command, the two passing ones, the refusal text, and the "Sized to this incident" note).
- Step creation in docket-core and `docket step create --help` (`--machine`, `--action`, `--run`, `--copy`, `--expect`).


## Tickets
docket-raf

## Skills
- `tdd`: a unit test plants the blocked instruction (refused with the exact text) and the two passing ones (accepted). The refusal test fails first.
- `verify-before-claiming`.


## Decisions already made
- Size the rule to the incident, as the ticket says: an instruction whose opening clause is a precondition (for example "with docket updated", "after installing", "once you update") and a step with no `--action`/`--run`/`--copy`. Do not try to judge every sentence.
- The refusal text is the ticket's, word for word. `ask.py step` and `closeout.py retire --keep --step` call `docket step create`, so they get it for free; do not edit the skills repo.


## Scope and boundaries
- docket-core step creation and its tests, and the CLI help if an example needs it (keep the help's example limit). No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and is in its publish gate now. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-nwi.43 (visual answer check, also a refusal at ticket-write time), docket-vra, docket-nwi.41, docket-mrx.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new test passes and failed before the change.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-raf --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-raf report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-raf --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-raf-step-precondition. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
