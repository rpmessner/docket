# Brief: docket-1ph.14

## This build
- Ticket: docket-1ph.14
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.14-backlog-epics on design/docket-1ph.14-backlog-epics
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.14-backlog-epics
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-1ph.14/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-1ph.14. Draw pictures of the Backlog tab organized by epic: each epic is one heading with its count and its tickets folded beneath it, and can be brought back as a unit. Unparented tickets sit in their own group. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.14` in `~/dev/utils/docket`.
- The Backlog tab today: `crates/docket-window/src/backlog.rs` (the group loop near line 777 splits rows into "New, not decided" and "Kept in Backlog").
- **docket-ys4 (built, not merged):** park a whole epic. Its branch `feat/docket-ys4-park-epic` (worktree `~/dev/utils/docket-ys4-park-epic`) adds a Backlog epic card with **Bring back epic** and a group record. Read its `builds/docket-ys4/report-r2.md` and evidence. Read the branch; don't merge it. This round must extend that card into the tab's organization, not invent a second epic control.


## Tickets
docket-1ph.14

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option.
- `verify-before-claiming`.


## Decisions already made
- One epic bring-back control: ys4's **Bring back epic**, shown on the epic heading. Ticket-level Approve and Keep in Backlog stay on rows.
- A child whose epic isn't itself in Backlog still shows under that epic's heading, with ticket-level controls only.
- Show at least two clearly different options for the heading and folding. For example: epic headings inside the existing New and Kept sections, versus epics as the top level with New and Kept as per-row states. Show where the count and the fold control sit. One button does one thing; no tab bars.
- States, with made-up data:
  - a realistic Backlog: two epics with several children each, one epic partly approved, some unparented tickets, and both sections;
  - an epic folded and unfolded;
  - after Bring back epic, with Undo.

  At 1198 dark and 658 light, plus `before.png` per state (today's flat list).
- Crop every picture tightly, so the options differ at a glance. At most 16 pictures in total.
- Native window captures in a private headless Sway, with made-up data, never the owner's window. Pictures go in `.pi/design/docket-1ph.14/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main` (f8e36412). The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings:
  - docket-c9s.3 (Work approvals context rows).
  - docket-1ph.12 (Go approval card pictures).
  - docket-1ph.11 (chat notice).
  - docket-ys4 (epic park; built).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-1ph.14/<state-slug>/<option-slug>.png`, every picture a distinct file. Send `[docket-1ph.14 images] <folder>` with one line per picture saying what differs.
- Then write the report: what each option does in one sentence, how it composes with ys4's card, your `ux-critique` findings and your recommendation.
- Report sent as `[docket-1ph.14 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.14 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.14-backlog-epics. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
