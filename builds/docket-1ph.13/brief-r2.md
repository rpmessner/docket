# Brief: docket-1ph.13

## This build
- Ticket: docket-1ph.13
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-1ph.13-herdr-path on fix/docket-1ph.13-herdr-path
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.13-herdr-path
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-1ph.13/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
On the Mac, with Docket opened from the Dock or Finder, Ask about this opens the chat and brings it to the front in Herdr, instead of saying it could not focus it. Every Herdr call the window makes finds `herdr-app` the way coordinator Start does. Linux is unchanged.


## This round
Main now passes the full gate: docket-p9m.19.9 merged as pull request 506 (`a5152365`). Your work was reviewed and accepted; only the gate is missing.

1. Fetch and merge `origin/main` into your branch, with a plain merge commit. Resolve small conflicts yourself. If a conflict needs a design decision or is more than about 30 lines, stop and tell me.
2. Rerun your focused tests.
3. Run the final gate from your brief's Done when once, from the main checkout's root. The gate takes turns through the gate queue, so waiting is normal.
4. Write `report-rN.md`, the next free number: the merge commit, the test and gate results, and anything that changed. Send `[<ticket> report] PATH`.

Don't push or open a pull request. The machine is loaded: keep the `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3` prefix.

## Read first
- `AGENTS.md`; `docket show docket-1ph.13` in `~/dev/utils/docket` (the lead: `focus_once` in `crates/docket-window/src/issue_chat.rs` runs bare `herdr-app` with no search path; Start builds one from `docket_platform::herdr::desktop_path()` in `connection/start.rs`; `show` in `crates/docket-window/src/machines/focus.rs` and `machines/focus/paired.rs` do the same bare call).


## Tickets
docket-1ph.13

## Skills
- `diagnosing-bugs` then `tdd`: nobody can open the Mac app from the Dock here. Reproduce the cause on Linux: run the window's focus path with `PATH=/usr/bin:/bin` and a fake `herdr-app` only in a directory `desktop_path()` adds; today it fails with FOCUS_FAILED, after the fix it focuses. A spawn failure (program not found) must be reported as such, not as a plain focus failure. Each test fails first.
- `verify-before-claiming`.


## Decisions already made
- Resolve `herdr-app` once the way Start does and use it for every Herdr call the window makes (issue chat focus, machine Focus, paired focus). No second mechanism.
- With Herdr closed the "Could not focus the chat. Open Herdr and try again." message still appears.
- The live check on the Mac is for the owner after install, or the work_mac checks session where it can; say in the report what to try.


## Scope and boundaries
- `crates/docket-window/src/issue_chat.rs`, `machines/focus.rs`, `machines/focus/paired.rs`, and tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and is about to publish. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-1ph.11 (chat buttons where chat cannot start; pictures done), docket-jh1, docket-vra, docket-raf, docket-nwi.43, docket-e7x.6.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The new tests pass and failed before the fix.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.13 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-1ph.13 report] PATH`, with a `## Review notes` section and a `## Try it` for the Mac.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.13 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.13-herdr-path. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
