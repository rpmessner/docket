# Brief: docket-geg

## This build
- Ticket: docket-geg
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-geg-zbus-advisory on fix/docket-geg-zbus-advisory
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-geg-zbus-advisory
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-geg/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-geg: make cargo-deny pass again by clearing advisory RUSTSEC-2026-0724 against zbus, which fails every docket gate today.


## Read first
- `AGENTS.md`; `docket show docket-geg` in `~/dev/utils/docket`.
- The failure: `builds/docket-nwi.22/gate-fail-1.log` in the main checkout (search for RUSTSEC-2026-0724). zbus 6.6.0 comes in through ashpd 0.14, oo7 and gpui_platform_linux, and the advisory says 6.9.0 fixes it. zbus 5.19.0 comes in through accesskit_unix, ashpd 0.13 and atspi, all pinned to `^5`.
- `deny.toml` and `scripts/gate.sh`.


## Tickets
docket-geg

## Skills
- No new behaviour to test. `verify-before-claiming`: show `cargo deny check advisories` failing before the change and passing after.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- zbus 6: `cargo update -p zbus@6.6.0 --precise <6.9.0 or later>`, changing only what that update needs. If it pulls in other bumps, list them in the report.
- zbus 5: if a fixed 5.x release exists, update to it the same way. If none exists, add one `[advisories] ignore` entry for RUSTSEC-2026-0724 in `deny.toml` with a `reason`: docket is a session-bus client only (accessibility, portals, keyring); the worst case is losing the bus until restart, not code execution; remove the entry once accesskit, ashpd and atspi move to zbus 6. Make sure the zbus 6 update is in place first, so the ignore doesn't hide it.
- No code changes, and no other dependency bumps.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-n0r.16, docket-n0r.8 (design round), docket-n0r.7 and docket-n0r.9 (merge rounds). Every open PR waits on this fix, so keep it small and quick.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- `cargo deny check` passes, with the before and after output in the report.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-geg --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the lock-file changes, the zbus 5 decision and its reason, and `## Review notes`. Send `[docket-geg report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-geg --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-geg-zbus-advisory. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
