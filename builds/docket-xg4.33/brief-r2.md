# Brief: docket-xg4.33

## This build
- Ticket: docket-xg4.33
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/showdone on feat/docket-xg4.33-show-done
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): showdone
- Base: 3dc6286fabc6f51c23a8a45165990188bb841be5
- Report: ~/dev/utils/docket/builds/docket-xg4.33/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-xg4.33 as the owner picked: Show Done, a toggle whose check matches whether the Board shows Done cards, replacing the Hide Done button that looks on while Done cards show.


## Read first
- `AGENTS.md`; `docket show docket-xg4.33` and `builds/docket-xg4.33/report.md` (the Show Done pictures and notes) in `~/dev/utils/docket`. The approved pictures are under `~/dev/utils/docket-assets/docket-xg4.33/`.


## Tickets
docket-xg4.33

## Skills
- `tdd`: pin each pictured state in a rendered window test before changing it; the first test must fail on the tip by showing the old button state.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Show Done on docket-q-5f3de3f6a96c717b. Blocked only uses the same checked/unchecked treatment, as pictured.
- Keep the Done (N) count when Done is hidden, including with Blocked only on.
- The saved filter keeps its meaning: an existing 'Done hidden' setting shows as Show Done unchecked.
- For the PR, capture before/after pairs per approved change: before on the integration tip you last merged, after on your head, into builds/docket-xg4.33/evidence/compare/<change>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.33 docket-q-5f3de3f6a96c717b 55a2596c404d8ca718a03ed1f2e9f0276238ab4f0bdb63a7a2a79f7ca41e0076 Show Done


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.33 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.33 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.33 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/showdone. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
