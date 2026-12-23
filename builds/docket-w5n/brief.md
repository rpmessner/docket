# Brief: docket-w5n

## This build
- Ticket: docket-w5n
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-w5n-mac-menu on fix/docket-w5n-mac-menu
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-w5n-mac-menu
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-w5n/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
On the Mac, a two-finger click on a List row opens the right-click menu and it stays open until the owner chooses something or clicks away, wherever on the row he clicked. Linux right-click and closing the menu by a real scroll outside it are unchanged.


## Read first
- `AGENTS.md`; `docket show docket-w5n` in `~/dev/utils/docket` (the lead: `menu_scroll` in `crates/docket-window/src/menu/popup.rs` dismisses an open menu on any scroll outside it, and a trackpad two-finger click can deliver a small scroll just after the press; the menu is moved when it would run off the window edge).
- How the window opens the menu on right-click and places it (`crates/docket-window/src/menu/`).


## Tickets
docket-w5n

## Skills
- `diagnosing-bugs` then `tdd`: a window input test that opens the row menu by right-click, then delivers a scroll with a negligible delta outside the menu straight after, fails today (the menu closes) and passes after the fix; a second test that a real scroll outside an open menu still closes it.
- `verify-before-claiming`.


## Decisions already made
- Nobody can do a two-finger click on the Mac from here: the build and the work_mac checks session have no trackpad, and the owner drives that machine himself. So prove the cause with the event-level test, not a live Mac capture. State in the report that the live Mac check is for the owner after install.
- Fix in the menu's scroll handling: ignore a scroll whose delta is negligible, or one that arrives within a short window after the menu opened. Pick one, say why, and name the threshold.
- No change to how the menu looks or where it is placed.


## Scope and boundaries
- `crates/docket-window/src/menu/` and its tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and should merge before your gate. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings in the same folder: docket-e7x.5 (local design pictures), docket-p9m.19.9 (main gate fix), docket-nwi.35, docket-nwi.40, docket-nwi.32.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Both window tests pass (the first failed before the fix); `cargo test -p docket-window menu` passes.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-w5n --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-w5n report] PATH`, with a `## Review notes` section and a `## Try it` for the owner on the Mac after install.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-w5n --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-w5n-mac-menu. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
