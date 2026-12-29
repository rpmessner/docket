# Brief: docket-2tn

## This build
- Ticket: docket-2tn
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/reviewcount on design/docket-2tn-review-count
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): reviewcount
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-2tn/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture a research result waiting for the owner's review raising the project badge and the Decisions total, like a question does, and dropping once accepted. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-2tn.md
- tickets/docket-u0h.md and its report (the Results tab and review rules)
- crates/docket-window: the project badge, Decisions tab total and Results tab counts as they render today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-2tn

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch with made-up data (one open question plus one waiting review), and capture the real window in headless sway at 1198 and 658, dark and light. Don't draw pictures by hand.
- Check whether a waiting review is also a question record; if so, say how double counting is avoided. Picture the counts before and after accepting the review.
- If there's one sensible look, picture one option named 'Counted' against the before; offer a second only if a real choice exists (for example whether the badge distinguishes reviews from questions).
- Picture within 16 pictures, and include one 'before' saved as .pi/design/docket-2tn/<first-change>/before.png.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-2tn images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-2tn report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-2tn --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/reviewcount. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
