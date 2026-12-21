# Brief: docket-7h9

## This build
- Ticket: docket-7h9
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-7h9 on feat/docket-7h9-mermaid
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mermaid
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-7h9/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-7h9 as the owner picked (Code below diagram): Mermaid blocks in the document reader draw as diagrams with the code one click away below, plus the states the design round pictured (drawing a large block off the UI thread, parse failure showing the code and the error). Renderer: native Rust inside the docket window, the owner's written answer; the Mermaid CLI only when a diagram must show in a browser or another medium, not in the window.


## Read first
- `AGENTS.md`; `docket show docket-7h9` in `~/dev/utils/docket` (including notes); the design round's report and pictures (`builds/docket-7h9/` and `~/dev/utils/docket-assets/docket-7h9/`); the document reader's Markdown rendering.


## Tickets
docket-7h9

## Skills
- `tdd` at the reader's rendered tests.
- `principles` (state-machine-skeleton for the render states).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Renderer: native Rust in the window. Choose a maintained crate or write a bounded renderer for the diagram types design packs use; say which and why in the report, and ask me before adding a dependency that pulls a JS engine or a browser.
- Size limit and off-thread drawing are required: a very large block never freezes the window (foreman's fm-ys4 lesson). A parse failure shows the code and the error.
- Native before/after captures with made-up data in private headless Sway, at the current tip and your head, in builds/docket-7h9/evidence/<change>/{before,after}.png with a manifest.json and a 'Captured: BASE HEAD' line in report.md. Name the changes as the design question did.
- The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-7h9 docket-q-48460bf79ca3ffd4 2c33e4eb1cf603f7f52e768ee37242d9b0157964a220c1bf5afb9c030c821472 Code below diagram


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-7h9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-7h9 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-7h9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-7h9. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
