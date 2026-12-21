# Brief: docket-39o

## This build
- Ticket: docket-39o
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-39o on fix/docket-39o-large-replies
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): bigstate
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-39o/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-39o: the window control protocol carries replies of any size, so `docket ui state` and `docket install-receipt publish` work against the running window again however much is on screen.


## Read first
- `AGENTS.md`; `docket show docket-39o` in `~/dev/utils/docket`.
- The window control protocol: docket-wire's read (16384-byte message-line cap) and its writers, the window's control server, and the CLI readers for `ui state` and `install-receipt publish`.
- `builds/docket-663/gate-fail-1.log`: a gate run where the fake window server saw 'missing or too long window message' while reading a small `Request::Send(Graph)`, in `window_address::only_live_sockets_count_and_selection_is_explicit`; not reproduced.


## Tickets
docket-39o

## Skills
- `diagnosing-bugs`: reproduce against a real window first (a scratch headless window with a state over 16 KB), not only a unit test.
- `tdd` at the protocol seam.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Since this coordinator's last reboot, `docket install-receipt publish` also fails with 'missing or too long window message', not only `ui state`; the install receipt is stuck at generation 58 and work_mac's updater depends on it. Fix both and prove both against a scratch window.
- Large replies travel in a length-prefixed body (which write already supports) rather than the header line. Keep request header limits as they are. Old and new peers: say what an older CLI sees from a newer window and the other way round, and make the failure a clear version message rather than 'too long'.
- Look at the 663 flake while you're in the reader: if a partial read or a missing frame boundary can produce the same error on a small message, fix it and pin it with a test; if not, say why.
- Nothing a user sees changes. Don't touch the owner's running window; use scratch windows in private headless Sway. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-39o --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-39o report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-39o --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-39o. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
