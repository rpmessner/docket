# Brief: docket-3gh

## This build
- Ticket: docket-3gh
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/mapledger on feat/docket-3gh-map-ledger
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mapledger
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-3gh/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-3gh as the owner picked: Map section, so the window's Work approvals ledger shows approved map work in its own Map section, not as 'Nothing is working on this', keeping the total and leaving only genuinely stuck tickets under 'Stuck · nobody on it'.


## Read first
- `AGENTS.md`; `docket show docket-3gh` and `builds/docket-3gh/report.md` (the Map section pictures, every pictured state, and the design pack) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-3gh/`. The throwaway prototype is a5f45e9a on design/docket-3gh-map-ledger.


## Tickets
docket-3gh

## Skills
- `tdd`: a rendered window test that fails on the tip with map work under Stuck.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Map section on docket-q-05242dbf286408f6. Build only what's pictured; anything else stays as it is and goes in report.md's open list.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- d9w (queued) will later move Work approvals under a Needs you tab; don't restructure tabs here.
- For the PR, write builds/docket-3gh/evidence/manifest.json (change, before, after per approved change key: ledger-narrow-dark, ledger-narrow-light, ledger-wide-dark, ledger-wide-light), and capture before on the integration tip you last merged, after on your head, into builds/docket-3gh/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-3gh docket-q-05242dbf286408f6 45786ce5e2717fd9d445c349398fde48fe8b148a72e9d2d9433ff044f3dacf86 Map section


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-3gh --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-3gh report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-3gh --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/mapledger. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
