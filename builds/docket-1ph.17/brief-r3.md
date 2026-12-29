# Brief: docket-1ph.17

## This build
- Ticket: docket-1ph.17
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.17-icon-design on design/docket-1ph.17-affordance
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.17-icon-design
- Base: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc
- Report: ~/dev/utils/docket/builds/docket-1ph.17/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Third design round for docket-1ph.17. The owner saw the tooltip round (docket-q-d22e81d851105218, pictures in builds/docket-1ph.17/report-r2.md) and wrote: "I'd rather just show it behind an area that makes it look like it has a tooltip, or have a tooltip icon next to it." Keep the short line and the tooltip with the reason, drop the "Hover for why." words, and show two options for how the line signals that it has a tooltip: (a) the line itself styled as hoverable (for example a dotted underline, with a hover state), and (b) an info icon beside the line that opens the tooltip. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.17` in `~/dev/utils/docket`.
- `crates/docket-window/src/issue_chat.rs` (`focus_until`, `focus_once` and the failure message) and the ticket's notes.


## Tickets
docket-1ph.17

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- Two options, named hover-area and info-icon; say which you recommend and match the window's existing tooltip and icon styles.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: the card with the short line (no tooltip), then the tooltip open for each cause (still opening, exited, Herdr error with its text). Before: today's single generic message. For each state, save hover-area.png and info-icon.png beside before.png; include one picture per option with the tooltip open.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-xg4.49 and docket-1ph.16 real builds; also docket-nwi.55 (slots), docket-e7x.10 and docket-e7x.9 (updater scripts), and design rounds docket-1ph.16, docket-1ph.17, docket-xg4.49, docket-xg4.50.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-1ph.17/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-1ph.17 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-1ph.17 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.17 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.17-icon-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
