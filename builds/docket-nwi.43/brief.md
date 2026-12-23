# Brief: docket-nwi.43

## This build
- Ticket: docket-nwi.43
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.43-visual-yes on fix/docket-nwi.43-visual-yes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.43-visual-yes
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-nwi.43/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A ticket's Visual change answer that starts with Yes but adds words ("Yes: the card shows …") is refused by `docket check` and `docket update`/`docket new`, with an error that names the ticket and says to write Yes alone, instead of silently counting as no answer.


## Read first
- `AGENTS.md`; `docket show docket-nwi.43` in `~/dev/utils/docket` (the 2026-12-21 case on docket-p9m.23).
- The Visual change parser in docket-core (the code that yields `visual: yes|no|null` in `docket show --json`) and how `docket check` reports ticket shape problems; `docket new --help` for the accepted answers.


## Tickets
docket-nwi.43

## Skills
- `tdd`: a fixture ticket with "Yes: words" under Visual change fails `docket check` with that error, and `docket update --body` with it is refused; "Yes", "No" and a Specified answer with quoted lines still pass. Each refusal test fails first.
- `verify-before-claiming`.


## Decisions already made
- Accepted answers and how they are stored do not change. Only an answer that starts with Yes or No followed by other text on the same line is refused.
- Existing tickets: run `docket check` on this repo's tickets in your worktree and list any that would now fail, in the report; do not edit them.


## Scope and boundaries
- The parser and check in docket-core and the CLI's error text; tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and is in its publish gate now. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-nwi.41 (`docket stalled` slot waits), docket-1ph.10, docket-1ph.11, docket-c9s.3, docket-c9s.4, docket-xg4.42 (pictures rounds).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new tests pass and failed before the change.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.43 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.43 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.43 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.43-visual-yes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
