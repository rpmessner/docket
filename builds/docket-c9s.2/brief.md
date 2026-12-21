# Brief: docket-c9s.2

## This build
- Ticket: docket-c9s.2
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/resume on design/docket-c9s.2-resume
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): resume
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-c9s.2/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-c9s.2: picture the footer's coordinator row when a coordinator's only labelled terminal came back as a bare shell after a reboot, offering Resume, beside the states it must not disturb (Live, conflict, Start). No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-c9s.2` in `~/dev/utils/docket`.
- The window's coordinator state (link.rs) and the footer's coordinator row; skills' coordinator-start (existing(), retire()) for what Resume runs.


## Tickets
docket-c9s.2

## Skills
- `prototype` on branch `design/docket-c9s.2-resume`; `design-pack`; `ux-critique` on every option; `ui-patterns` for the Resume wording and what happens while it runs and if it fails.
- `verify-before-claiming`.


## Decisions already made
- Pictures are native window captures with fake Herdr listings and made-up data in private headless Sway, at 1198 dark and 658 light, cropped to the footer plus one full-window context shot. Before = today's footer for the bare-shell case.
- States to show: bare shell (Resume), Resume running, Resume failed, and for comparison Live, conflict and no terminal (Start), so the owner sees the new state among the old ones. Offer two options only where there's a real fork (for example, Resume as a footer button versus inside the coordinator popover).
- At most 8 changes per option. Pictures go in .pi/design/docket-c9s.2/<change>/<option>.png plus before.png. Send me the folder; I publish them. Report options, change keys and your recommendation in builds/docket-c9s.2/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-c9s.2 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-c9s.2 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/resume. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
