# Brief: docket-c9s.4

## This build
- Ticket: docket-c9s.4
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-c9s.4-open-build on proto/docket-c9s.4-open-build
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.4-open-build
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-c9s.4/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-c9s.4: pictures of a control on a ticket card, shown while the ticket is building, that takes the owner to its build session in Herdr. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-c9s.4` in `~/dev/utils/docket`.
- How the window already focuses a terminal: `crates/docket-window/src/issue_chat.rs` (focus) and the coordinator focus; how build terminals are found by their `ticket=<id>` Herdr label.


## Tickets
docket-c9s.4

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the wording, including the "build ended" message.
- `verify-before-claiming`.


## Decisions already made
- An earlier round (2026-12-20) left a prototype on branch at `dd018726` (worktree `~/dev/utils/openbuild`, 16 pictures in its `.pi/design/`). It ended without a report. Read it and reuse what fits (you may cherry-pick its prototype commit). Do not edit that old worktree.
- The owner disliked a Focus button that did two things depending on what was selected: this control does one thing (open this ticket's build session) and appears only while a live build exists. No tab bars.
- Docket must keep working with Herdr not running: then no control shows.
- Settle in the pictures which cards get the control (Board, Work approvals, Graph, ticket reader) and what a build on another machine shows; show at least two clearly different options for where the control sits and how it reads.
- States: a building ticket's card; the same card after the build ended between drawing and pressing (the card says so); a ticket with no build (no control). At 1198 dark and 658 light, plus `before.png` per state.
- Crop every picture tightly to the card, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-c9s.4/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept. Do not touch the owner's Herdr; use a private Herdr or a stub.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-c9s.3 (Work approvals context pictures round), docket-xg4.42, docket-xg4.45 (pictures rounds). Others: docket-e7x.5, docket-w5n, docket-nwi.32, docket-nwi.33.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-c9s.4/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-c9s.4 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, which cards get it, what a build on another machine shows, your `ux-critique` findings and recommendation.
- Report sent as `[docket-c9s.4 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-c9s.4-open-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
