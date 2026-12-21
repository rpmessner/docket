# Brief: docket-6fl

## This build
- Ticket: docket-6fl
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-6fl on fix/docket-6fl-idle-cpu
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): idlecpu
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-6fl/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-6fl: an idle docket window uses little CPU. Diagnose which refresh triggers fire, how often, and why each re-read is full rather than incremental; then fix the causes so `gh pr list` and `hc exec ... remote snapshot` run at their poll interval, not back to back, and file reads drop from about 25 MB/s.


## Read first
- `AGENTS.md`; `docket show docket-6fl` in `~/dev/utils/docket` (the 2026-12-20 measurements).
- The window's background workers: file watching and refresh triggers, the pulls reader (gh pr list), the remote machine snapshot (hc exec), and wait-history reads.


## Tickets
docket-6fl

## Skills
- `diagnosing-bugs`: measure first in a scratch window (private headless Sway, a scratch repo with made-up tickets, a fake gh and fake hc that log each call), with a busy-builds case where files change; record the trigger counts before any fix.
- `tdd` for each cause, at the seam that owns it (for example, a poller that must not start a second run while one is in flight).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Never measure or attach to the owner's running window; scratch windows only. Any herdr-core or window your tests start is yours to stop by PID.
- Fix causes, not symptoms: no simply raising intervals. A poll must not overlap itself or re-run because its own write fired a file event; re-reads should be limited to what changed where that's simple.
- Report before and after in the ticket's terms for the scratch window: CPU of the background workers, read bytes per second, and calls per minute for gh and hc, idle and with builds changing files. Nothing a user sees changes; if freshness of what's shown would change (for example, a slower pull refresh), ask me first.
- The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6fl --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-6fl report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-6fl --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-6fl. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
