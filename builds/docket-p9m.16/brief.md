# Brief: docket-p9m.16

## This build
- Ticket: docket-p9m.16
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-p9m.16 on fix/docket-p9m.16-check-entries
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): p9m16
- Base: d5c0f73e0f7fc0bd56032102ffec4cec8bbb87b0
- Report: ~/dev/utils/docket/builds/docket-p9m.16/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.16: docket's merge verdict by project type also reads head-bound stage-log check entries (gate and review), so a personal or prototyping pull request still merges after a gate rerun, fix round or skipped review when a passing check is recorded at the pushed head; production answers are unchanged.


## Read first
- `AGENTS.md`; `docket show docket-p9m.16` in `~/dev/utils/docket` (read its Notes: the sk-zss.3 entry shape, including optional "tested" on gate checks); docket-bzn's report under builds/docket-bzn/ (PR #423, just merged: the typed verdict this extends); docs/specs merge-types spec if present.


## Tickets
docket-p9m.16

## Skills
- `tdd`: the ticket's How to check list as verdict tests first.
- `principles`, `code-review`, `verify-before-claiming`.


## Decisions already made
- Trust a check entry at the pushed head. For a gate entry with "tested" that differs from head, accept it only if you verify the tested→head step under sk-mar's rule (clean base merge, trees differ only in paths the documents commit wrote); otherwise ignore it. Say in the report which you implemented.
- For a given head the latest entry of each check kind wins; entries for other heads are ignored. Production verdicts and guards unchanged.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with RED, GREEN and the gate and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.16 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.16 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.16 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.16. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
