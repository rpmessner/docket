# Brief: docket-vra

## This build
- Ticket: docket-vra
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-vra-symlink-path on fix/docket-vra-symlink-path
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-vra-symlink-path
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-vra/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
`tests::question_list_uses_the_validated_ticket_snapshot` passes on macOS, and if the cause is a path spelling mismatch (a repo reached through a symlinked path, as `/var` → `/private/var` on the Mac), the product bug is fixed: `Questions::list_for` finds the validated ticket snapshot whichever spelling the repo path has.


## Read first
- `AGENTS.md`; `docket show docket-vra` in `~/dev/utils/docket` (the Mac failure, `questions.rs:59:47`, and the guess).
- `crates/docket-core/tests/questions.rs`, `Questions::list_for`, `Repository::load` and where the validated ticket snapshot is stored and looked up.


## Tickets
docket-vra

## Skills
- `diagnosing-bugs` then `tdd`: on Linux, a test that builds its repo under a symlinked temp folder and reaches it through the symlink reproduces the Mac failure before the fix. If it does not reproduce, stop and tell me what you found before changing anything.
- `verify-before-claiming`.


## Decisions already made
- Fix the lookup so both spellings of the same repo find the same snapshot (canonicalize once where the key is made, or compare canonical paths). Do not weaken the test.
- Nobody here can run the Mac check: after your gate, report the head; I ask the work_mac checks session to run `scripts/mac/check.sh --full`. Say in the report whether `guard.rs:114` (an earlier failure with the same `/private/var` shape) is the same cause.


## Scope and boundaries
- docket-core ticket and question loading and its tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and is in its publish gate now. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-nwi.43 (visual answer check), docket-nwi.41, docket-mrx (pictures round).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The symlinked-path test passes and failed before the fix; `cargo test -p docket-core --test questions` passes.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-vra --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-vra report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-vra --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-vra-symlink-path. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
