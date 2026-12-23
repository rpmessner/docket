# Brief: docket-xg4.43

## This build
- Ticket: docket-xg4.43
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.43-card-gap on proto/docket-xg4.43-card-gap
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.43-card-gap
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-xg4.43/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.43: find why some Board cards leave an empty line between the ticket id and the title, and picture the cards without it. The owner confirms before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.43` in `~/dev/utils/docket`, and the captures it names in `builds/docket-xg4.37.1/evidence/board-slot/`.
- Board card layout in `crates/docket-window/src/` on `main`.


## Tickets
docket-xg4.43

## Skills
- `diagnosing-bugs`: find what occupies the empty row on those cards and why only some cards get it. `prototype` on this throwaway branch; `verify-before-claiming`.


## Decisions already made
- An earlier round (2026-12-20) left 8 pictures in `~/dev/utils/cardgap/.pi/design/` (no prototype commit). It ended without a report. Read them; do not edit that old worktree. They were made on 40833877.
- First check whether `main` (29730edb) still shows the gap with the same made-up Atlas fixture. If it does not, capture the same cards at 1198 dark and 658 light, name the commit that fixed it if you can, write the report saying so, and stop: there is nothing to pick.
- If it does: what a card says, its marks and lanes do not change. Prototype the fix and capture before and after for the same cards at 1198 dark and 658 light. If the empty row holds something that should show (a note, a mark), show two options for where it goes instead; otherwise one after is enough.
- Crop every picture tightly to the affected cards. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-xg4.43/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-xg4.41 (Board and List states), docket-gi0, docket-1ph.12 (pictures rounds), docket-1ph.13, docket-jh1, docket-e7x.6.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate. Save each picture as `.pi/design/docket-xg4.43/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-xg4.43 images] <folder>` with one line per picture, then write the report with the cause, what each picture shows and your recommendation.
- Report sent as `[docket-xg4.43 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.43 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.43-card-gap. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
