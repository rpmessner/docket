# Brief: docket-7h9

## This build
- Ticket: docket-7h9
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-7h9 on feat/docket-7h9-mermaid
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mermaid
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-7h9/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-7h9 as the owner picked (Code below diagram): Mermaid blocks in the document reader draw as diagrams with the code one click away below, plus the states the design round pictured (drawing a large block off the UI thread, parse failure showing the code and the error). Renderer: native Rust inside the docket window, the owner's written answer; the Mermaid CLI only when a diagram must show in a browser or another medium, not in the window.


## This round
The coordinator is now t5cg. This is the fix round t4d6 promised after reviewing report-r2 at 04b0dd3b.

Findings to fix:

1. The source pane draws an extra blank row at the bottom, the fence's trailing newline, in both `code-open` and the syntax-error pane. Remove it, with a test that the rendered source for a fence has no trailing empty line.
2. Check that the open chevron of the disclosure is vertically centred on its label, closed and open. Fix it if it is off; say what you measured either way.

Then finish for publication:

3. Merge the current base. Main is the work branch again (#416, 4b438090) but does not yet contain today's merges, so for this round merge the old branch tip: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD` (87e8c8a9; it includes the Review desk, #494, and the Change list, #492). If the document reader moved or the merge conflicts beyond the reader's own files, stop and tell me.
4. Recapture every approved change key of your pick "Code below diagram": before at 87e8c8a9 and after at your merged head, private headless Sway, made-up documents, never the owner's window. Update `~/dev/utils/docket/builds/docket-7h9/evidence/manifest.json` with one row per change key (`change`, `before`, `after`; see `builds/docket-xg4.40/evidence/manifest.json`).
5. The owner has rejected two sets of pictures today because the right-hand panel in them shows two tab bars (Tickets/Decisions and Review desk). If the document reader is captured inside that panel, crop each picture to the reader so the judgment is about the diagram and its code, and say so in the report.
6. Final gate at the merged head from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-7h9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Tests can no longer reach live Herdr, so the scratch runtime wrapper is no longer needed. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
7. Report to the path in this brief: the two fixes, the new `Captured:` line with full SHAs, a `Visual change:` line per change key, "Differs from the pictures" (native routing and palette, mirrored sequence actors, Merman diagnostic wording, the "Drawing stopped" state the owner has not seen), Not verified (macOS, scroll anchor), and `## Review notes`. Send `[docket-7h9 report] PATH` to t5cg.

Running siblings: docket-c9s.2 (footer coordinator popover); it does not touch the reader.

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
