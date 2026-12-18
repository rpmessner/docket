# Brief: docket-web

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-cardwrap on fix/docket-web-card-wrap. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-haiku-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-web`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-web --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-web question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-web/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-web/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-web images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-web/report-r2.md, not inside this worktree. Then run `hc send t2j6 "[docket-web report] ~/dev/utils/docket/builds/docket-web/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-web to the owner's pick, Wrap (docket-q-1b48dfcde3aab859), on the Graph tab's epic map. The close confirmation ("Close epic? Undo reopens without restoring approval.") wraps inside its card with Confirm and Cancel below; long Finished titles wrap in full; the Active card's ID and copy button sit inline on the counts line; the Finished count is top-aligned to the title's first line; column floors rise (2 columns from 600 px, 3 from 900, 4 from 1200). The design round found the cause: since docket-b1a the confirmation text is a bare child of a flex-wrap row with no min-width-0 wrapper.


## Read first
- `AGENTS.md`; `docket show docket-web` and `docket question show docket-q-1b48dfcde3aab859` in the main checkout `~/dev/utils/docket`.
- The round's report `builds/docket-web/report.md` (regression diagnosis, root-cause commits) and `builds/docket-web/evidence/design-pack.md` if present.
- The approved pictures on disk: `~/dev/utils/docket-assets/docket-web/<view>/wrap.png` for graph-map-1198-narrow-dark, graph-map-1198-split-dark, graph-map-1198-split-light, graph-map-658-dark, graph-map-658-light.
- `docs/specs/visual-system.md`; `crates/docket-window/src/backlog.rs` (`Shell::finished_controls`) and the Graph epic map (`Overview::tiles`).


## Tickets
docket-web. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the window seam: a test that the confirmation text's bounds stay inside its card at 536, 658 and 767 px pane widths, and that long Finished titles are not cut by the card's bottom; failing first.
- Captures: real whole-window `Request::Shot` with made-up data at the five pictured views; `ux-critique` your after captures against the approved pictures and fix drift.
- `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against cd47da014d6aa7a38597e48350d48cbed828b033: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Owner picked Wrap. Ellipsis is out.
- The bounds rule goes in once (a min-width-0 wrapping container for card text), not per card.
- docket-s8y (hover controls reserving their space) and docket-5de (Mac top bar) follow this build in the same files; don't do them here, but don't make them harder.
- The owner saw a title cut by the card's bottom and a horizontal scroll on work_mac; Linux didn't reproduce those. Say in the report what your change does for them; the coordinator arranges a Mac check.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-web devserve up`; otherwise use the launch owner docket-cardwrap. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-web/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-web docket-q-1b48dfcde3aab859 0126ff0c7fbeca35f8db8e0bbd0944833600759de67aa5ec7a753ccc007890fc Wrap


## Done when
- Evidence in `~/dev/utils/docket/builds/docket-web/evidence/` with `manifest.json` entries `{"change": "docket-web/<view>", "before": "before-<view>.png", "after": "after-<view>.png"}` for exactly the five pictured views; before at the current integration tip without your change.
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-web --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-web report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-web --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-cardwrap. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
