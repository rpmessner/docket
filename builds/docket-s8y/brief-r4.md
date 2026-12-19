# Brief: docket-s8y

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/hoverreflow on fix/docket-s8y-hover-reflow. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-haiku-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-s8y`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-s8y --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- Stop only processes you started, by the PID you recorded when starting them. Never `pkill -f`, `killall` or a name pattern: it can kill another session's gate run.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-s8y question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-s8y/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-s8y/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-s8y images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-s8y/report-r4.md, not inside this worktree. Then run `hc send t2j6 "[docket-s8y report] ~/dev/utils/docket/builds/docket-s8y/report-r4.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Fix docket-s8y: hover- and focus-revealed controls (copy-ID icon, row actions, chip extra buttons) and hover/selection outlines must never change layout. Reserve their space at all times in the base layout (shown or hidden without size change; outlines drawn inside or as an overlay), across Board cards, List rows, Timeline rows, PR cards, the reader header and top-bar chips. Write the rule into the window's shared styles and design rules so later builds follow it.


## This round
The dotfiles coordinator, who owns the guard, diagnosed the refusal. It fails closed when the destination of a write ending in `config/docket/config.toml` is an unresolved variable. Their accepted form uses a literal path:

    printf "repos = ['/tmp/s8y-sway/demo']\n" > /tmp/s8y-sway/config/docket/config.toml

`$S` is fine everywhere else.
1. Set up the sandbox with that literal path for the config write. Start your headless sway and the scratch `docket ui` there, never the owner's desktop.
2. Merge the tip if it has moved again.
3. Capture with made-up data: befores at the integration tip, afters at head. Capture the Finished card and a timeline row, each at rest and hovered, at 1198 dark and 658 light. Write `manifest.json` as a list of {change, before, after} rows, and put `Captured: <full tip> <full head>` in your report.
4. Stop everything you started.
5. Locked-free gate, `timeout 3600 … closeout.py gate`, then report.

If anything else is refused, stop and send me the exact command and refusal.

## Read first
- `AGENTS.md`; `docket show docket-s8y` in the main checkout `~/dev/utils/docket` (the owner's words are under Visual change).
- `crates/docket-window`: the shared styles/theme helpers, the copy-ID control, and each row kind named above; the window's design rules document.


## Tickets
docket-s8y. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: reproduce first in a window test that hovers the Board Finished card and measures element bounds before and during hover; it must fail on the tip.
- `tdd`: one bounds-stability test per row kind, failing first.
- `ux-critique` on before/after captures; `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against f538a2dcf0b12fc0f3e08a8d63c0d0cd4b5b2fb4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Fix it once in shared layout helpers, not per row with magic offsets.
- Nothing else about the look changes: same icons, same colors, same positions when shown. Captures before and after with hover on the Board Finished card (1198 and 658, dark and light) go in the report; anything that looks different beyond the reflow going away is a question first.
- Real input in E2E only on a headless sway with its own XDG dirs; never the shared desktop.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-s8y devserve up`; otherwise use the launch owner hoverreflow. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-s8y/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Specified: the owner described the look
> the outlines on the board tab under finished can still cause text to reflow inside, a lot of these hover icons that come in are causing reflow app-wide, we should probably account for them in the base layout

## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-s8y --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-s8y report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-s8y --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/hoverreflow. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
