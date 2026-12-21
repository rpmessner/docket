# Brief: docket-1ph.4

## This build
- Ticket: docket-1ph.4
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/phoneinbox on design/docket-1ph.4-phone-inbox
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): phoneinbox
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-1ph.4/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-1ph.4: picture the phone inbox, a read-only Needs you list running in a Herdr terminal on a phone (Questions, Your steps and Pull requests, grouped, with details), and the states the spec names: loading, complete-empty 'Nothing needs you', partial read with a warning, error, a selected item's details, 'Owner access required' on a write, and 'Review in Docket on desktop' on a pictured design question. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-1ph.4` in `~/dev/utils/docket`.
- `docs/specs/phone-inbox.md` (decisions 3, 6 and 7 and the terminal interaction table) and `docs/specs/phone-inbox.design.md`; follow both, and note in the report anything the pictures make you doubt.
- The shared owner operations from docket-1ph.3 (#465, merged) for what the list reads.


## Tickets
docket-1ph.4

## Skills
- `prototype` on branch `design/docket-1ph.4-phone-inbox`; `design-pack`; `ux-critique` on every option; `ui-patterns` for loading, empty, partial and error copy; `ux-laws` for touch targets and row density on a phone.
- `verify-before-claiming`.


## Decisions already made
- Pictures are real terminal renders, not drawings: render a prototype program in a terminal at a phone size (about 40 and 60 columns, dark and light) with made-up data in at least two projects, and capture it. Herdr's own chrome is out of scope.
- Offer two or three whole-screen options where there's a real fork (for example: one grouped list with details opening full-screen, versus a list with details inline under the selected row, versus tabs per kind). Each option shows the same states. At most 8 changes per option; before.png is 'new' (there's no phone inbox today), so say so.
- Pictures go in builds/docket-1ph.4/evidence/<change>/<option>.png. Made-up data only. Report options, change keys and your recommendation in builds/docket-1ph.4/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-1ph.4 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-1ph.4 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/phoneinbox. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
