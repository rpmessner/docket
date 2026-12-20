# Brief: docket-xg4.28

## This build
- Ticket: docket-xg4.28
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/ruledlist on feat/docket-xg4.28-ruled-list
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): ruledlist
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.28/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.28 as the owner picked: Ruled list, so the Board's sections come in urgency order and Finished is a compact ruled list with right-aligned counts, visibly different from the filled rows of open work.


## Read first
- `AGENTS.md`; `docket show docket-xg4.28` and `builds/docket-xg4.28/report.md` (the Ruled list pictures and every pictured state) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.28/`.


## Tickets
docket-xg4.28

## Skills
- `tdd`: pin each pictured state in a rendered window test first, failing on the tip.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Ruled list on docket-q-c169d72725780c00. Build only what's pictured; anything else stays as it is and goes in report.md's open list.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- xg4.24 (#440), xg4.33 (#439) and xg4.36 (publishing) also change the Board (status marks, Done filter, outside-epic ID font); don't touch those parts.
- Close-out needs a before and after picture per approved change and docket's PR allows 16 pictures; if the question has more than 8 changes, say so before capturing.
- For the PR, capture before/after pairs per approved change key: before on the integration tip you last merged, after on your head, into builds/docket-xg4.28/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.28 docket-q-c169d72725780c00 d84c264faedf62b28dd7d8f3d4e0e2ac634e0e894369f015895a20307e10f71c Ruled list


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.28 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.28 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.28 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/ruledlist. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
