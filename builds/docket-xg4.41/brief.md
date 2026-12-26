# Brief: docket-xg4.41

## This build
- Ticket: docket-xg4.41
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.41-unread-state on proto/docket-xg4.41-unread-state
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.41-unread-state
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-xg4.41/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.41: pictures of a claimed ticket with an unreadable hold or question, shown the same way on the Board and the List. Today the Board puts it in Blocked and the List marks it Stalled. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.41` in `~/dev/utils/docket`.
- How the Board and the List decide a ticket's display state on `main`, and how the footer's stalled count follows the Board.


## Tickets
docket-xg4.41

## Skills
- `design-pack`; `prototype` on this throwaway branch; `ux-critique` on each option.
- `verify-before-claiming`.


## Decisions already made
- An earlier round (2026-12-20) left 12 pictures in `~/dev/utils/unreadstate/.pi/design/` (no prototype commit). It ended without a report. Read them and reuse what fits. Do not edit that old worktree.
- One shared display-state rule for both views. Show two options: "Blocked in both" (the List follows the Board, with the reason it is blocked: the hold or question cannot be read) and "Stalled in both" (the Board follows the List and the footer count includes it). What counts as stalled for readable tickets does not change.
- States, with made-up data: the Board lane and the List row for the same ticket, at 1198 dark and 658 light, plus `before.png` per state.
- Crop every picture tightly to the lane or the row, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-xg4.41/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-xg4.39 and docket-1ph.12 (pictures rounds), docket-1ph.13, docket-jh1, docket-raf, docket-nwi.43, docket-e7x.6.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-xg4.41/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-xg4.41 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, your `ux-critique` findings and recommendation.
- Report sent as `[docket-xg4.41 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.41 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.41-unread-state. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
