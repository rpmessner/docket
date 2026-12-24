# Brief: docket-c9s.6

## This build
- Ticket: docket-c9s.6
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.6-queue-preview on design/docket-c9s.6-queue-preview
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.6-queue-preview
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-c9s.6/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-c9s.6. Draw pictures of a Work approvals row's Queue line saying where an unapproved ticket would enter the build line if approved now, beside today's "N waiting · M free". The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-c9s.6` in `~/dev/utils/docket`.
- The slot reader and ranking: `crates/docket-core/src/slots/reading.rs` (how a ticket's place is ranked, `Queued.place`, `Reading.free`). In the report, say whether a read-only preview can reuse the real ranking without writing the journal, and what it costs per row.
- docket-c9s.3 (Work approvals Compact lines; built, not merged; branch `feat/docket-c9s.3-work-context`) is the row this extends. Read its branch, `builds/docket-c9s.3/report-r2.md` and its evidence, and prototype on top of that look. Don't merge it.


## Tickets
docket-c9s.6

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for wording.
- `verify-before-claiming`.


## Decisions already made
- A preview never reads as a reservation, and writes nothing.
- Show at least two clearly different wordings or placements. For example: "Would enter at #3 · 2 waiting · 1 free" on the Queue line, versus a separate muted hint.
- States:
  - an unapproved ticket that would start at once (a free slot);
  - one that would wait behind others;
  - one that can't start yet (blocked or needs design);
  - an approved ticket in the line (today's place).

  At 1198 dark and 658 light, plus `before.png`.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main` (f8e36412). The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Sibling design round: docket-c9s.7 (the Origin line on the same row).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-c9s.6/<change>/<option-slug>.png`. Use one folder per change and width (e.g. `would-wait-1198-dark`), with `before.png` in each folder. Use made-up data and crop tightly to the row. At most 16 pictures.
- Send `[docket-c9s.6 images] <folder>` with one line per picture saying what differs.
- Once I return the pinned commit, write the report: what each option does in one sentence, the preview proposal, your `ux-critique` findings, your recommendation, and one `Image:` line per picture, in the order I give.
- Report sent as `[docket-c9s.6 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.6-queue-preview. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
