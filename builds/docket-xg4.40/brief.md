# Brief: docket-xg4.40

## This build
- Ticket: docket-xg4.40
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/revdot on design/docket-xg4.40-revision-dot
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): revdot
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-xg4.40/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.40: picture the revision-mismatch dot drawn whole at the Local tab's top-right corner when remote machine tabs are listed, instead of half hidden above the last remote tab. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-xg4.40` in `~/dev/utils/docket` (it names the cause: revision_marker is positioned on the group local_machine returns, and machine_bar appends remote tabs to that group).
- `crates/docket-window/src/machines/view.rs` around local_machine and machine_bar.


## Tickets
docket-xg4.40

## Skills
- `prototype` on branch `design/docket-xg4.40-revision-dot`; `design-pack`; `ux-critique` on every option.
- `verify-before-claiming`.


## Decisions already made
- Pictures are native window captures, not drawings: render the window at the current tip (before) and with a prototype fix (after) in private headless Sway, made-up data, with a revision mismatch and two remote machines, at 1198 dark and 658 light; crop to the machine tabs plus a full-window context shot.
- Offer one option unless there's a real fork (for example, whether the dot overlaps the tab's top edge as before or sits inside the tab's corner); at most two. Also capture the no-remote-machines case to show it's unchanged.
- Pictures go in .pi/design/docket-xg4.40/<change>/<option>.png plus before.png. Send me the folder; I publish them. Report options, change keys and your recommendation in builds/docket-xg4.40/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.40 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.40 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.40 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/revdot. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
