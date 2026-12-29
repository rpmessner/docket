# Brief: docket-xg4.42

## This build
- Ticket: docket-xg4.42
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.42-footer-fit on proto/docket-xg4.42-footer-fit
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.42-footer-fit
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-xg4.42/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.42: pictures of how the footer fits its controls at narrow widths so nothing is cut off at the right edge (today the Builds button loses its border below about 693 px, and with the stalled chip its label is cut at 658 px; in the epic-focused footer the stalled chip covers Focus). The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.42` in `~/dev/utils/docket`, including both notes (the epic-focused footer variant; no Resume button will be added).
- The footer code in `crates/docket-window/src/` on `main` and the crops in `builds/docket-xg4.37.2/evidence/local-footer/`.


## Tickets
docket-xg4.42

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option.
- `verify-before-claiming`.


## Decisions already made
- An earlier round (2026-12-20) left a prototype on branch `design/docket-xg4.42-narrow-footer` at `63bf85f3` (worktree `~/dev/utils/narrowfoot`: options Condense and Wrap, 13 pictures in its `.pi/design/docket-xg4.42/`, and `builds/docket-xg4.42/evidence/design-pack.md`). It ended without a report. Read it and reuse what fits (you may cherry-pick its prototype commit), but drop every Resume case: the footer gets no Resume button (docket-c9s.2 picked Popover). Add the stalled chip and the epic-focused footer. Do not edit that old worktree.
- First sweep today's footer from 1198 px down to the window's minimum, with and without a coordinator row (No coordinator / Start coordinator), with and without the stalled chip, and the epic-focused variant. Report the widths where each control is cut.
- Show at least two clearly different options for the narrow footer (for example: lower-priority controls shorten to icons with tooltips; or the footer wraps to a second line; or less-used controls move into a menu). Each control keeps what it does; the wide layout does not change. No tab bars; one button does one thing.
- Worst-case fixture: coordinator row plus stalled chip, at 658 px; plus the epic-focused footer at 658 px.
- Dark and light, plus `before.png` per state.
- Crop every picture tightly to the footer, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-xg4.42/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-nwi.34 (lapsed grants; its picked option may add a footer warning), docket-xg4.35 (pull request card, finishing). Others: docket-e7x.5, docket-w5n, docket-nwi.32, docket-nwi.33.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-xg4.42/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-xg4.42 images] <folder>` with one line per picture saying what differs, then write the report with the width sweep, what each option does in one sentence, your `ux-critique` findings and recommendation.
- Report sent as `[docket-xg4.42 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.42 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.42-footer-fit. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
