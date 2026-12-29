# Brief: docket-p9m.19.17

## This build
- Ticket: docket-p9m.19.17
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.17-rebuild-resume on fix/docket-p9m.19.17-rebuild-resume
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.17-rebuild-resume
- Base: 5889f43d33f72a11ad833d470eb1ac6b0df89290
- Report: ~/dev/utils/docket/builds/docket-p9m.19.17/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A prepared, untouched build for a ticket whose earlier build was freed must rank as `new` and get a grant, even when the ticket has other worktrees or its preparation predates docket-p9m.19.16. Today docket-nwi.15 ranks as `resume` forever, so its `new` launch never redeems. Ticket: docket-p9m.19.17 (`docket show docket-p9m.19.17`, which has the live evidence).


## Read first
- `docket show docket-p9m.19.17` and `docket show docket-p9m.19.16`; p9m.19.16's report and pr.md are in `builds/docket-p9m.19.16/` in the main checkout.
- p9m.19.16's change: the slot reader's replacement detection in `crates/docket-core/src/slots/reading.rs` (`build_attempts` and `replay_attempts`) and its CLI tests in `crates/docket-cli/tests/slots.rs` (`a_build_prepared_after…`).
- Live state, read-only: `grep '"ticket":"docket-nwi.15"' ~/.local/share/docket/wait-history.jsonl | tail`, `git -C ~/dev/utils/docket worktree list | grep nwi.15`, and `builds/docket-nwi.15/loop.md` in the main checkout.
- `docs/specs/collision.md` decisions 2 and 3.


## Tickets
docket-p9m.19.17

## Skills
- `diagnosing-bugs`: first find which input makes nwi.15 read as `resume`. Candidates: the extra worktrees (`wip/docket-nwi.15-slot-model`, `feat/docket-nwi.15-slot-proof`), the preparation predating p9m.19.16, or the `unavailable_roster` verdict. Reproduce that shape as a failing CLI test in `crates/docket-cli/tests/slots.rs` before changing code.
- `tdd` at the slots CLI seam; `verify-before-claiming`.


## Decisions already made
- Admission policy doesn't change: unknown footprints still serialize per collision spec decision 3. Only the job ranking (`new` against `resume`) is in scope.
- A live build's resume, a live fix round, and an already-redeemed launch keep their existing treatment (p9m.19.16's tests must still pass).
- Don't touch the live nwi.15 worktrees, branches or journal; read only.


## Scope and boundaries
In: the slot reader's replacement detection and its tests.
Out: launch.py and the skills repo (if the right fix is there, stop and report it); collision admission; protected files.
Running siblings: docket-nwi.45 and docket-nwi.46 (merge rounds also editing `slots/reading.rs` and `tests/slots.rs`: keep your hunk small and say which lines you touched). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- A failing-then-passing CLI test reproduces nwi.15's shape and shows a `new` grant, with p9m.19.16's tests still green.
- The report names the cause in nwi.15's live data, and says what nwi.15 will read after install: a `new` grant, or `held_by` its collision blockers.
- Final gate, run once from the main checkout's root, running both commands in this order: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.17 --gate-timeout 3300 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with `## Review notes`. Send `[docket-p9m.19.17 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.17 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.17-rebuild-resume. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
