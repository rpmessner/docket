# Brief: docket-7kz

## This build
- Ticket: docket-7kz
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-7kz on fix/docket-7kz-wire-flake
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): wireflake
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-7kz/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-7kz: find and fix why window_address::only_live_sockets_count_and_selection_is_explicit can fail under load with the fake listener reading an empty or unterminated request ('missing or too long window message').


## Read first
- `AGENTS.md`; `docket show docket-7kz` in `~/dev/utils/docket`.
- `builds/docket-663/gate-fail-1.log` (the failure), the test, its fake server, and the client write/read path in docket-wire.
- docket-39o (PR 477, not merged): it changes the reply limit in docket-wire. Leave that limit alone and keep your change small so the two merge cleanly.


## Tickets
docket-7kz

## Skills
- `diagnosing-bugs`: reproduce under load first (loop the test while a CPU-heavy job such as another nice -n 19 cargo test runs), and find whether the client can close or time out before its request line is flushed, or the fake server reads too early.
- `tdd`: a deterministic test that pins the race (for example a fake that delays or a client that is paused at the boundary) fails before the fix.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Fix the cause in the code at fault. If it's the product client (a real bug users could hit), fix it there and say so; if it's only the fake server, fix the fake. Don't just raise timeouts.
- Done means the loop passes several hundred times under load; record the count and the reproduction in the report.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-7kz --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-7kz report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-7kz --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-7kz. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
