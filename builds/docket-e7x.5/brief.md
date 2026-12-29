# Brief: docket-e7x.5

## This build
- Ticket: docket-e7x.5
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-e7x.5-local-pics on feat/docket-e7x.5-local-pics
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.5-local-pics
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-e7x.5/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A project that is not linked can be set to keep its design pictures on the machine: its design questions take local PNGs under the ticket checkout, show them in the window, and give design approval on the owner's pick, with nothing pushed to the project's remote.


## Read first
- `AGENTS.md`; `docket show docket-e7x.5` in `~/dev/utils/docket`.
- The linked-project version this extends: docket-3tw (`git log --oneline -S 'linked repo design images must be local paths'`, commit 9468096b and its neighbours). `crates/docket-core/src/evidence.rs` (`Source::for_repo`, `valid_local_path`, `open_local`), `crates/docket-core/src/question/design.rs` (`all_local`, `images`), `crates/docket-core/src/question/store/design.rs` (`validate_chains`).
- How project settings are declared and read today, and what `docket guard paths --json` reports for them (settings keys are something the guard hook protects).
- docket-nwi.35 (running in parallel) adds a consumer contract listing the settings keys consumers must know; a new key needs a row there. Its branch is `feat/docket-nwi.35-consumer-contract`; read it, don't merge it.


## Tickets
docket-e7x.5

## Skills
- `tdd` at the core and CLI seams, one failing test first per line under Done when.
- `codebase-design`: the setting decides the source in one place (`Source::for_repo`); callers do not test the setting themselves.
- `verify-before-claiming`.


## Decisions already made
- One project setting, off by default, that selects local pictures for an unlinked project. Name it plainly and say in the report its exact name and where it lives: the Mac's skills coordinator keys its closeout change off this exact name.
- With it on: design evidence is relative PNG paths under the ticket checkout (`builds/<ticket>/...`), checked with the existing local rules; a pr-assets URL is refused; a pick gives design approval exactly as for pr-assets pictures.
- A linked project keeps Local as today; an unset unlinked project keeps PrAssets.
- The window shows these pictures the way it already shows a linked project's local pictures. If anything in the window would look different from a linked project's local pictures, stop and tell me.
- Nothing in this change may name or describe any real project on another machine: the repo is public. Use made-up fixtures.


## Scope and boundaries
- `crates/docket-core` (evidence source, settings, design question store) and `crates/docket-cli` tests; README or `docs/` line for the setting.
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. If the guard's list of protected settings keys lives in a protected file, stop and tell me.
- The dispatch side (closeout's design-round retire and design-question step) is the skills repo's; change nothing there.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (55b1b39a). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, wrap long test runs in `timeout 600`.
- Running siblings: docket-nwi.35 (consumer contract; settings keys), docket-nwi.40 (question records), docket-xg4.46 merged soon (pull request pictures), docket-ys4, docket-nwi.42.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests pass for: with the setting on, a design question with local PNG evidence under `builds/<ticket>/` is accepted and a pick gives design approval; a pr-assets URL is refused; a path that escapes the checkout or is not a PNG is refused; an unset unlinked project still requires pr-assets URLs; a linked project is unchanged.
- Final gate from the main checkout's root (a timeout spent entirely in the gate queue is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.5 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-e7x.5 report] PATH`, with the setting's exact name and location, whether docket-nwi.35's contract needs a row for it, and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.5 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-e7x.5-local-pics. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
