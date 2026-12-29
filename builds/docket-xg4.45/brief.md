# Brief: docket-xg4.45

## This build
- Ticket: docket-xg4.45
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.45-range-label on proto/docket-xg4.45-range-label
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.45-range-label
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-xg4.45/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.45: pictures of the pull request Change list's range label at 658 px when scrolled to the end of a 10-change pull request, today ("Showing 7–10" while only rows 8–10 are visible, because row 7's bottom gutter is in view) and with the label counting only rows you can see ("Showing 8–10"). The owner confirms before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.45` in `~/dev/utils/docket`, including the owner's specified look: the wording stays the same; only the numbers change.
- The Change list and its range label in `crates/docket-window/src/pulls/` on `main`.


## Tickets
docket-xg4.45

## Skills
- `prototype` on this throwaway branch; `verify-before-claiming`.


## Decisions already made
- One look only, as the owner specified: same wording, corrected numbers. Show it as two options so the owner can confirm or keep today's behaviour: "Visible rows" (the fix) and "Today" is not needed as an option; instead give two thresholds for when a partly visible row counts, as the two options: "Any of its content shows" and "At least half of it shows". A row whose only visible part is its padding or gutter never counts in either.
- States: scrolled to the end, and scrolled partway with a row cut in half at the top, at 658 light and 1198 dark, plus `before.png` per state.
- Crop each picture tightly to the Change list with its range label, so the numbers and the visible rows can be compared at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-xg4.45/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-xg4.35 (pull request card, finishing), docket-xg4.42 (footer pictures round). Others: docket-e7x.5, docket-w5n, docket-nwi.32, docket-nwi.33.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-xg4.45/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-xg4.45 images] <folder>` with one line per picture giving the label and the visible rows, then write the report with what each option does in one sentence and your recommendation.
- Report sent as `[docket-xg4.45 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.45 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.45-range-label. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
