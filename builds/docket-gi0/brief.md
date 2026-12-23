# Brief: docket-gi0

## This build
- Ticket: docket-gi0
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-gi0-factory-view on proto/docket-gi0-factory-view
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-gi0-factory-view
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-gi0/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-gi0: pictures of a factory view in Graph: the factory's stage graph drawn as a flow, each live build sitting in its current stage across projects, the owner's gates marked, off-graph moves shown, so one look tells where every build is and where work piles up. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-gi0` in `~/dev/utils/docket`, and the owner's pick it follows (docket-q-e59f2ec5fa9ea796: stages on graph nodes first, docket-elz; this view after).
- The factory definition `~/dev/utils/skills/factory/factory.yaml` (read only) and how docket reads each build's stage (`loop.md` Stage log, the `stage` field in `docket show --json`); the Graph view on `main`.


## Tickets
docket-gi0

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option.
- `verify-before-claiming`.


## Decisions already made
- An earlier round (2026-12-20) left a prototype at `d6d4cdba` ("two native factory views", worktree `~/dev/utils/factoryview`, 6 pictures). It ended without a report. Read it and reuse what fits (you may cherry-pick its prototype commit). Do not edit that old worktree.
- Every running build appears once, in the stage its log records; gates (Go, design question, Approve) are visibly distinct; off-graph moves are shown; a project not on the factory shows its builds as unstaged rather than hiding them. No tab bars; one button does one thing.
- Show at least two clearly different layouts (for example: stages left to right with builds stacked as chips under each; or a swimlane per project across the stages).
- Made-up data: about a dozen builds across three projects, a pile-up at one stage, one off-graph move, one unstaged project. At 1198 dark and 658 light, plus `before.png` (today's Graph) per width.
- Crop every picture tightly to the view, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-gi0/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-xg4.39, docket-xg4.41 and docket-1ph.12 (pictures rounds), docket-1ph.13, docket-jh1, docket-nwi.43, docket-e7x.6.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-gi0/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-gi0 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, where its data comes from, your `ux-critique` findings and recommendation.
- Report sent as `[docket-gi0 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-gi0 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-gi0-factory-view. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
