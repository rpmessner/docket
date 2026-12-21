# Brief: docket-7h9

## This build
- Ticket: docket-7h9
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/mermaid on design/docket-7h9-mermaid
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mermaid
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-7h9/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-7h9: picture how docket's document reader draws Mermaid blocks as diagrams, with the code one click away, plus the states a reader meets: drawing (large block, off the UI thread), drawn, too large for the size limit, and failed to parse (code plus error). Also recommend the renderer approach. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-7h9` and its epic docket-c9s in `~/dev/utils/docket`; the reader's Markdown rendering in crates/docket-window; foreman's fm-ys4 lesson if you can find it in ~/dev (a huge diagram froze the window).


## Tickets
docket-7h9

## Skills
- `research` for the renderer: options that work in a Rust GPUI app without a browser (for example a Rust Mermaid layout crate rendering to SVG, or shelling out to the Mermaid CLI with a cache), weighing fidelity to the Mermaid CLI, dependency weight, and running off the UI thread with a size cap. Save findings via `docket doc path note research mermaid-renderer`.
- `prototype` on branch `design/docket-7h9-mermaid`; `design-pack`; `ux-critique` on every option; `ui-patterns` for the loading, too-large and error states.
- `verify-before-claiming`.


## Decisions already made
- Use made-up design-pack content with a flowchart, a state diagram and a sequence diagram; picture them at 1198 dark and 658 light.
- Options only where the fork is real: for example how the code is reached (a Code toggle on the diagram vs a collapsed code block under it). At most 8 changes per option, each with before.png; pictures in builds/docket-7h9/evidence/<change>/<option>.png.
- The renderer choice goes in report.md as a recommendation with the research link; it's not a picture question unless it changes what the owner sees.
- Report options, change keys and recommendations in builds/docket-7h9/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-7h9 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-7h9 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-7h9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/mermaid. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
