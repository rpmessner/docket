# Brief: docket-xg4.34

## This build
- Ticket: docket-xg4.34
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/footerline on feat/docket-xg4.34-footer-one-line
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): footerline
- Base: 3dc6286fabc6f51c23a8a45165990188bb841be5
- Report: ~/dev/utils/docket/builds/docket-xg4.34/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-xg4.34 as the owner picked: One line, so the window footer at narrow widths shortens Herdr and slot status text cleanly (whole words, with the full text on hover) instead of cutting it mid-word, and stays one row.


## Read first
- `AGENTS.md`; `docket show docket-xg4.34` and `builds/docket-xg4.34/report.md` (the One line pictures, tooltips and the 1198px notes) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.34/`.


## Tickets
docket-xg4.34

## Skills
- `tdd`: pin each pictured state in a rendered window test at 658 and 1198 before changing it; the first must fail on the tip by showing a mid-word cut.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked One line on docket-q-dd45f05d1b674a87, not the recommended Two rows. The footer stays one row at every width.
- Shortened labels keep whole words and show the full text in a tooltip, as pictured. At 1198 the footer is unchanged.
- nwi.17 and nwi.18 changed the footer's slot text recently: build on the current tip and keep their wording, shortening only where it doesn't fit.
- For the PR, capture before/after pairs per approved change: before on the integration tip you last merged, after on your head, into builds/docket-xg4.34/evidence/compare/<change>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.34 docket-q-dd45f05d1b674a87 aa28b294e6de11e8a01793378bdc3764d6532cd42084aa76f1269c4f292ffde0 One line


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.34 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.34 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.34 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/footerline. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
