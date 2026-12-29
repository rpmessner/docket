# Brief: docket-c9s.3

## This build
- Ticket: docket-c9s.3
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-c9s.3-context on proto/docket-c9s.3-context
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.3-context
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-c9s.3/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-c9s.3: pictures of Work approvals rows that show how each ticket fits the larger work, with the four items the owner chose. The owner picks the look before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-c9s.3` in `~/dev/utils/docket`, including the owner's answer (docket-q-16ff43c35bd74285): all four on each ticket: the epic line (parent title, one-line goal, progress), dependencies (unblocks and waits on), queue effect (queue position and free slots) and origin (who raised it, from what, when).
- Work approvals in `crates/docket-window/src/go/view.rs` and `go/new.rs` on `main`.


## Tickets
docket-c9s.3

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the wording.
- `verify-before-claiming`.


## Decisions already made
- An earlier round (2026-12-20) left a prototype on branch `design/docket-c9s.3-context` at `60d04d2b` (worktree `~/dev/utils/fitcontext`, 12 pictures in its `.pi/design/`). It ended without a report. Read it and reuse what fits (you may cherry-pick its prototype commit); check it against the owner's four items below. Do not edit that old worktree.
- All four items show for every ticket under an epic. A standalone ticket shows no epic line and no empty placeholder; a ticket with no dependencies shows none.
- Approve, keep and move actions and the Approved section's state words do not change. No tab bars; one button does one thing.
- Show at least two clearly different layouts (for example: a compact second line of four short labels under the title; or a small context panel that the row's existing card shows beside the proposal answers). Four items on one row is an overflow risk: show each option at 1198 dark and 658 light.
- Fixture with made-up data: one ticket under an epic with dependencies both ways, one standalone ticket, one epic row. Plus `before.png` per width.
- Crop every picture tightly to the Work approvals rows, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-c9s.3/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-xg4.42 (footer pictures round), docket-xg4.45 (range label pictures round). Others: docket-e7x.5, docket-w5n, docket-nwi.32, docket-nwi.33.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-c9s.3/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-c9s.3 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, where the data for each of the four items comes from today (or that it does not exist yet), your `ux-critique` findings and recommendation.
- Report sent as `[docket-c9s.3 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-c9s.3-context. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
