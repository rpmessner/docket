# Brief: docket-xg4.8

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-graphtoolbuild on feat/docket-xg4.8-graph-toolbar. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model google-ai-ultra/gemini-4-neon --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-xg4.8`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-xg4.8 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-xg4.8 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-xg4.8/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-xg4.8 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-xg4.8/report.md, not inside this worktree. Then run `hc send t2j6 "[docket-xg4.8 report] ~/dev/utils/docket/builds/docket-xg4.8/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-xg4.8 in the Graph toolbar: status counts as icon plus bare count for all four statuses (Blocked, Ready, Building, Done) in the same order as Board, List and the legend; zero counts and Done as muted plain text, tinted pills only above zero; fits in one row at 658 and the 1198 split pane as pictured.


## Read first
- `AGENTS.md`; `docket show docket-xg4.8` and `docket question show docket-q-d14b70bdaa8d4730` in the main checkout `~/dev/utils/docket`.
- The round's report `builds/docket-xg4.8/report.md` and design pack (`builds/docket-xg4.8/evidence/design-pack.md` or `builds/docket-xg4.8/design-pack.md`) for the picked option's details.
- `docs/specs/visual-system.md` and the shared styles in `crates/docket-window/src/theme.rs` and `kit`.


## Tickets
docket-xg4.8. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the window seam (`input_tests`, `Request::Shot`) for behaviour; captures for looks.
- `ux-critique` on your own after captures against the approved pictures; fix drift before reporting.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Owner picked 'All four' (docket-q-d14b70bdaa8d4730).
- Word labels are not part of this pick; the two-row toolbar is docket-xg4.26.
- Discard the round's throwaway prototype; build it properly in the real code.


## Scope and boundaries
- Branch `feat/docket-xg4.8-graph-toolbar` in worktree `~/dev/utils/docket-graphtoolbuild`, from the current integration tip. Never push or open a pull request.
- Questions as `[docket-xg4.8 question] ...` with `hc send t2j6`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-xg4.8 devserve up`; otherwise use the launch owner docket-graphtoolbuild. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-xg4.8/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.



## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
The same pictures are on disk under ~/dev/utils/docket-assets/docket-xg4.8/ (read them there).
Build the owner's pick, option 'All four' from docket-q-d14b70bdaa8d4730 (approved). The approved pictures are the spec: graph-1198-split-dark: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-dark/icon-count-all.png?raw=true; graph-1198-split-light: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-light/icon-count-all.png?raw=true; graph-658-dark: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-dark/icon-count-all.png?raw=true; graph-658-light: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-light/icon-count-all.png?raw=true. Match them; anything a user sees beyond them is a question first. Evidence: real whole-window `Request::Shot` captures with made-up data at the same views, in `~/dev/utils/docket/builds/docket-xg4.8/evidence/` with `manifest.json` entries `{"change": "docket-xg4.8/<view>", "before": "before-<view>.png", "after": "after-<view>.png"}` for exactly these views: graph-1198-split-dark, graph-1198-split-light, graph-658-dark, graph-658-light. Before is the integration tip without your change.


## Done when
- Run the final gate without asking, under the shared lock, from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.8 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-xg4.8 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-graphtoolbuild. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
