# Brief: docket-nm3

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macshortcuts on fix/docket-nm3-mac-shortcuts. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model google-ai-ultra/gemini-4-neon --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-nm3`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-nm3 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-nm3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-nm3/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-nm3 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-nm3/report.md, not inside this worktree. Then run `hc send t2j6 "[docket-nm3 report] ~/dev/utils/docket/builds/docket-nm3/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Fix docket-nm3: on the Mac, with the docket window focused, Cmd-Q quits, Cmd-W closes the window, Cmd-H hides, Cmd-M minimises and Cmd-A/C/X/V work in text fields. Linux Ctrl shortcuts stay as they are.


## Read first
- `AGENTS.md`; `docket show docket-nm3` in the main checkout `~/dev/utils/docket`.
- `crates/docket-platform/src/desktop/shortcuts.rs`, `window_key` in `crates/docket-window/src/view.rs`, and how the app starts on macOS.
- GPUI's macOS platform source (in the cargo git checkout of the pinned gpui revision): how it delivers key equivalents (`performKeyEquivalent`, app menus, `cx.set_menus`, `cx.bind_keys` and actions). Read the pinned revision; don't guess the API.


## Tickets
docket-nm3. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: this desktop is Linux, so the Mac can't be driven here. Establish from GPUI's macOS source exactly why Command keystrokes don't reach `window_key`, and name it in the report. Unconfirmed lead: macOS routes Command shortcuts through the app menu's key equivalents; docket registers no menu or actions.
- `tdd` at the window's key handling where it can be tested on Linux (for example actions dispatched by keybinding produce the same effects as `window_key`).
- `codebase-design`: keep one table of shortcuts; Mac menu items and Linux key handling read from it, not two lists.
- `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 7c5c9450d97f17372f8ccf8cbabefc59e30115af: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Standard Mac app menu behaviour (Quit, Hide, Minimise, Close Window, Edit menu with Cut/Copy/Paste/Select All) is expected; no new commands beyond the ticket.


## Scope and boundaries
- Branch `fix/docket-nm3-mac-shortcuts` in worktree `~/dev/utils/docket-macshortcuts`, from the current integration tip. Never push or open a pull request.
- Never run anything on work_mac or my_mac; I ask the work_mac docket session to check it at your head. If a menu bar entry becomes visible on the Mac, tell me: that's a visible change I must show the owner.
- Questions as `[docket-nm3 question] ...` with `hc send t2j6`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-nm3 devserve up`; otherwise use the launch owner docket-macshortcuts. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-nm3/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Before the full gate, ask `[docket-nm3 question] gate?` (gates run one at a time); run it with `closeout.py gate docket-nm3 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` from the main checkout. The Mac build must compile: include `scripts/mac/check.sh`'s compile step if it runs on Linux, else say so.
- Report sent as `[docket-nm3 report] PATH`, naming the cause and the exact Mac steps for the check.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nm3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-macshortcuts. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
