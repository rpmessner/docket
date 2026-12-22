# Brief: docket-p9m.19.9

## This build
- Ticket: docket-p9m.19.9
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-p9m.19.9-forge-host on fix/docket-p9m.19.9-forge-host
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.9-forge-host
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-p9m.19.9/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
`main` passes the full gate again: the collision model test file stops naming the forge host, so the forge boundary test passes and pull requests can publish. Urgent: every publish fails until this lands.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.9` in `~/dev/utils/docket`.
- `crates/docket-core/tests/forge_boundary.rs` (what it scans and allows), `crates/docket-core/src/slots/reading/collision_model.rs:341`, `crates/docket-core/src/forge.rs` (`Repo`, `Repo::pull`, `WEB`, `PULL`, `Remote::parse`).
- The repo skill `verify-collisions` (`.agents/skills/verify-collisions/`).


## Tickets
docket-p9m.19.9

## Skills
- The failing test already exists: `cargo test -p docket-core --test forge_boundary` fails on `main`. Make it pass.
- `verify-collisions` after the change; `verify-before-claiming`.


## Decisions already made
- Build the address through the forge module. Prefer an existing public route (for example `Remote::parse` of a remote, then `Repo::pull`) if it needs no host literal outside forge; otherwise add one small `#[cfg(test)] pub(crate)` helper in `forge.rs` beside `Repo::pull`.
- Do not change `forge_boundary.rs` or its allowed list, and do not change the model's search, bounds or pinned state counts.


## Scope and boundaries
- `crates/docket-core/src/slots/reading/collision_model.rs` and, if needed, `crates/docket-core/src/forge.rs`. Nothing else.
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- `cargo test -p docket-core --test forge_boundary` passes (and failed before); `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` passes with the same state counts.
- Final gate from the main checkout's root, run once with the longer limit because of machine load: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-p9m.19.9 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.9-forge-host. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
