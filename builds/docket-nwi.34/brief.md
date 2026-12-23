# Brief: docket-nwi.34

## This build
- Ticket: docket-nwi.34
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.34-lapsed on proto/docket-nwi.34-lapsed
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.34-lapsed
- Base: 6ee38e4a65850acb191ccfe78d667acd3f6b8841
- Report: ~/dev/utils/docket/builds/docket-nwi.34/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-nwi.34: pictures of how a slot grant that ran out unused shows in the window, so the owner sees "grants are lapsing" instead of an idle queue that looks healthy, and can pick before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-nwi.34` in `~/dev/utils/docket`, including the incident in Details (8 grants lapsed in one project, nothing in the window said so).
- What docket already records on a lapse (frees the slot, returns the job to the line, pauses new grants to the project until the next capacity read) and `docket slot launch-failed`: `crates/docket-core/src/slots/`. The pictures show those facts; they do not change them.
- Where stalls show today: the footer's Stalled button and its List filter, the Board's Stalled lane with reasons, the "Coordinator handoff" shelf, and the project row and capacity readout (`docs/specs/status-vocabulary.md` on `main`).
- docket-nwi.41 (filed): `docket stalled --json` will name the job kind of each slot wait; keep the JSON side compatible with it.


## Tickets
docket-nwi.34

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the wording; `ux-laws` for placement.
- `verify-before-claiming`.


## Decisions already made
- A lapse must be visible where the owner already looks for stalls; it must not need a new tab bar or panel (he rejects tab bars).
- Show at least two clearly different options (for example: a stall reason on the ticket's Board card and Stalled List row, "Grant ran out unused · 3 times"; a project-level line beside the capacity readout, "3 grants ran out unused"; both), each on the same made-up fixture: one project with three lapsed grants and no launch, one healthy project with a running build, slots free.
- Also show, in the option you recommend, the launcher's reason beside the lapse ("launcher refused: <reason>") if `docket slot launch-failed` were to carry one, and say in the report whether that needs a CLI change.
- A grant started in time shows none of this: include one picture proving the healthy project is unchanged.
- States at 1198 dark and 658 light; one `before.png` per state (today's window on the same fixture).
- Crop every picture tightly to the part that changes, so the options look different at a glance; the owner answered an earlier question today with "I don't see any differences". Keep the right-hand Review desk out of frame. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-nwi.34/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept. What docket records on a lapse does not change.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (6ee38e4a). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-ys4 (Board epic rows and Backlog tab), docket-2tn (review counts), docket-xg4.35 (pull request cards), docket-nwi.30 (slot ranks), docket-nwi.35, docket-e7x.4, docket-nwi.40, docket-p9m.19.8, docket-e8q.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-nwi.34/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-nwi.34 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, your `ux-critique` findings and recommendation, and whether the reason needs a `docket slot launch-failed` change.
- Report sent as `[docket-nwi.34 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.34 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.34-lapsed. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
