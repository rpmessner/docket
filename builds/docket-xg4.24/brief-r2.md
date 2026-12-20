# Brief: docket-xg4.24

## This build
- Ticket: docket-xg4.24
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/statusvocab on feat/docket-xg4.24-status-vocabulary
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): statusvocab
- Base: 7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e
- Report: ~/dev/utils/docket/builds/docket-xg4.24/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.24's single status vocabulary across ticket views as the owner picked: Pause bars for the Stalled mark, and Row badges for an epic's Children list.


## Read first
- `AGENTS.md`; `docket show docket-xg4.24` and `builds/docket-xg4.24/report.md` (both questions' pictures) in `~/dev/utils/docket`.
- The shared styles from docket-xg4.23 (closed): use them, don't add new ones.


## Tickets
docket-xg4.24

## Skills
- `tdd`: pin each pictured state in a rendered window test before changing it.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Stalled mark: Pause bars (docket-q-f098cf7f5d3faa08).
- Epic Children list: Row badges (docket-q-3bae96bbd3ab7dc7), not status groups.
- Every view that shows a ticket status uses the same words and marks; list each changed view in report.md with a before/after capture.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.24 docket-q-f098cf7f5d3faa08 30f651ea357780b7c160a4ceda92d7f210ced8a21528074f6013d18866b1aca3 Pause bars


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.24 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.24 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.24 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/statusvocab. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
