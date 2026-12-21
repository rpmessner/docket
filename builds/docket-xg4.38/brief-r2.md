# Brief: docket-xg4.38

## This build
- Ticket: docket-xg4.38
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/changelist on feat/docket-xg4.38-change-list
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): changelist
- Base: ee9052ddaa91e9a4fefb92d3f67f156688522182
- Report: ~/dev/utils/docket/builds/docket-xg4.38/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick for docket-xg4.38, **Change list** (docket-q-0bc27effc585d2e9): a pull request with more than 8 changes publishes and reviews with one before/after pair per change, scrolled as named pairs that each open full size.


## Read first
- `AGENTS.md`; `docket show docket-xg4.38` and `docket question show docket-q-0bc27effc585d2e9` in `~/dev/utils/docket`.
- The design round's report `builds/docket-xg4.38/report.md` (Body check, Change list option pictures and notes) and its design pack under `builds/docket-xg4.38/evidence/`. Its prototype commit is on local branch `archive/design/docket-xg4.38-pictures` for reference; don't merge it.
- The Pull requests picture code (`owner_ops::pull::design_evidence` and the window's PR card/pager) and the PR body parser.


## Tickets
docket-xg4.38

## Skills
- `tdd`: start with a failing test for a 20-picture (10-pair) body that publishes, binds every pair to its approved change and requires each picture's check.
- `implement`, `code-review`, `ux-critique` on the native captures, `verify-before-claiming`.


## Decisions already made
- Change list as pictured: named pairs in a scrolling list, each opening full size; card shows the total. Match the approved pictures; report anything that differs under 'Differs from the pictures'.
- Body check per the report: drop the PR-specific picture-count cutoff, use a 64 KiB UTF-8 PR-body budget checked before parsing with an explicit size error, keep binding to approved change keys, capture refs and unique pinned pictures, and the locked approval recheck of every side.
- Native captures with made-up data in private headless Sway at 1198 dark and 658 light, before at the current integration tip and after at your merged head; merge the current tip before the final capture.
- Until docket-nwi.31 lands, every test and gate runs with a scratch XDG_RUNTIME_DIR and HC_SOCKET and no real hc on PATH. If the gate fails only on pull::observations::tests::records_pin_changes_..., rerun once (known flake, docket-p9m.19.8).


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.38 docket-q-0bc27effc585d2e9 a9258e32631bd98346e075174504a5279eeb74e0352af2acec49d0fb32262512 Change list


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.38 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.38 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.38 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/changelist. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
