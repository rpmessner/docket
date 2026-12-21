# Brief: docket-d9w

## This build
- Ticket: docket-d9w
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/dashboard on design/docket-d9w-dashboard
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): dashboard
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-d9w/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: exhaust the design space for one tab replacing Inbox and Work approvals: everything that needs the owner (questions, Your steps, pull requests waiting for Approve, Go work) in one place, with the tab's name part of each option. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-d9w.md
- crates/docket-window: the Inbox (Saved and Dismissed filters), Work approvals, Questions, Your steps and Pull requests screens and the tab bar counts as they render today
- the prototype skill's UI branch (exhaust the design space), design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-d9w

## Skills
- prototype
- design-pack
- ux-critique
- ui-patterns


## Decisions already made
- Make 4 or more radically different layouts (for example a single priority-sorted feed, grouped sections, a two-pane list and detail, a kanban by kind), each with its own tab name, built from the window's real styles and components on a throwaway branch, and captured in headless sway. Don't draw pictures by hand.
- Run ux-critique on each; drop one only if it's clearly worse and say why. Keep at least 4.
- Same made-up data in every option: two questions, a pictured design question, a step, two pull requests, Go work in hand and stuck. Show the count on the tab and say how it equals the old two tabs' total.
- Picture each option at 1198 dark plus one other size or theme where it differs, within 16 pictures, and include one 'before' saved as .pi/design/docket-d9w/<first-change>/before.png.
- Every action from both old tabs must be reachable in each option; list in the report where each one went.
- Commit any throwaway prototype source on your design branch before reporting so the worktree is clean.
- Never push, publish or open a pull request.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-d9w images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-d9w report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-d9w --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/dashboard. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
