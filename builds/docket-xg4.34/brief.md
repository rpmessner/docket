# Brief: docket-xg4.34

## This build
- Ticket: docket-xg4.34
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/narrowfooter on design/docket-xg4.34-narrow-footer
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): narrowfooter
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.34/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the window footer at narrow widths so no status text is cut mid-word: Herdr's state and the slot status stay readable, wide-width wording unchanged. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.34.md
- crates/docket-window: the footer (Herdr status, coordinator, stalled pill, Check-ins, running/slot status, Set build limit) as it renders today
- docs/specs/footer*.md on spec/docket-xg4.21-footer if present (git show), so options don't contradict the approved footer spec
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.34

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch with made-up data, and capture the real window in headless sway. Don't draw pictures by hand.
- Offer 2 named options (for example short forms by priority, versus the footer wrapping to two lines below a breakpoint). Picture each at 658 dark and light, a middle width where it first changes (say ~900), and 1198 to show wide is unchanged, with the longest real status texts (Herdr's hc-not-found message, a stalled pill, 'Running: unknown · Approved work waits for Herdr'). Stay within 16 pictures, and include one 'before' at 658 saved as .pi/design/docket-xg4.34/<first-change>/before.png.
- Name each short form's full text in its tooltip and say so in the report.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.34 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.34 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.34 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/narrowfooter. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
