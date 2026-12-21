# Brief: docket-c9s.5

## This build
- Ticket: docket-c9s.5
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-c9s.5 on fix/docket-c9s.5-no-autostart
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): noautostart
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-c9s.5/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-c9s.5: docket's Herdr reads on Linux never start a herdr-core when none is listening, matching macOS's passive preflight; with no core, docket reports Herdr offline, and with one running its reads are unchanged.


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
