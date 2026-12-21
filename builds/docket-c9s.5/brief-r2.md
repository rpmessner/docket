# Brief: docket-c9s.5

## This build
- Ticket: docket-c9s.5
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-c9s.5 on fix/docket-c9s.5-no-autostart
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): noautostart
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-c9s.5/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-c9s.5: docket's Herdr reads on Linux never start a herdr-core when none is listening, matching macOS's passive preflight; with no core, docket reports Herdr offline, and with one running its reads are unchanged.


## This round
The coordinator is now t5cg. Your pull request #482 (approved earlier at 2abaacf1) can no longer merge: the base moved and it conflicts. This is the conflict round, and it carries two checks the owner asked for.

1. Merge the current base. Main is the work branch again (#416, 4b438090) but does not yet contain today's merges, so merge the old branch tip, which is the superset your pull request will meet: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD` (87e8c8a9). A trial merge conflicts in `Cargo.lock`, `crates/docket-cli/tests/commands.py`, `crates/docket-cli/tests/support/mod.rs`, `crates/docket-core/src/herdr.rs`, `crates/docket-platform/Cargo.toml` and `crates/docket-platform/src/herdr.rs`. The tip's side includes #490 (tests can no longer reach live Herdr from test builds). Resolve keeping both: your passive reads (docket never starts a Herdr core where none runs) and the tip's test isolation. Regenerate `Cargo.lock` with cargo, don't hand-merge it.
2. The gap between docket's listening check and hc connecting (the core dies in between and hc autostarts one): close it on our side if you can. If you can't, say so plainly in the report as an accepted small gap with the reason. The owner's rule: no requests to Herdr upstream; fix it here or record the gap.
3. The held-socket case: a plain connect to the core socket may succeed while the core is dead, because a holder process keeps the socket. Test it with a scratch core in a private runtime folder: start it, kill the core but keep the holder, and see whether your probe still accepts. If it does, handle it on our side so docket still starts nothing, with a test. Never touch the owner's live core or its socket.
4. Rerun your tests. Final gate at the merged head from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.5 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
5. Report to the path in this brief: how each conflict was resolved, the outcome of 2 and 3 with the exact commands and output, and `## Review notes`. Send `[docket-c9s.5 report] PATH` to t5cg. Don't push.

Running siblings: docket-c9s.2 (footer coordinator popover, reads coordinator state through `link.rs`), docket-e8q (macOS menus in docket-platform; it may also touch `crates/docket-platform/Cargo.toml`).

## Read first
- `AGENTS.md`; `docket show docket-c9s.5` in `~/dev/utils/docket`.
- `builds/docket-39o/report.md`, 'Scratch cleanup and follow-up': which calls ran (window_snapshot's hc ls in docket-core's herdr.rs, hc machine ls in the window's machines transport) and that checked_client skips the passive preflight on Linux.
- How macOS's passive preflight decides a core is listening, and `hc --skill` for whether hc has a no-autostart flag or a passive status call.


## Tickets
docket-c9s.5

## Skills
- `diagnosing-bugs`: first reproduce the autostart with a scratch XDG_RUNTIME_DIR and no core, then prove no herdr-core process appears after the fix.
- `tdd` at the hc client seam.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- One shared preflight for every docket hc read on both platforms, not per-call patches. Prefer hc's own passive or no-autostart mechanism if it has one; otherwise check the socket the same way macOS does.
- Don't touch the owner's Herdr or runtime: tests use scratch runtimes only, and any core your tests start is yours to stop by PID, verified by its XDG_RUNTIME_DIR, before you finish.
- Nothing a user sees changes beyond Herdr showing offline where it already would without a core. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.5 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-c9s.5 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.5 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-c9s.5. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
