# Brief: docket-4kb.23

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-jumpmenu on fix/docket-4kb.23-jump-menu. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.23`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.23 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.23 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.23/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.23 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.23/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.23 report] ~/dev/utils/docket/builds/docket-4kb.23/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Fix the Graph's epic jump menu, which closes as soon as it opens in the real window. The owner, after pull request 239 was installed: "clicking on the dropdown in the graph view, the dropdown immediately disappears after it opens, nothing keeps it open". Then check every other menu added today for the same fault.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.23` in the main checkout `~/dev/utils/docket`).
- The `diagnosing-bugs` skill: reproduce before fixing. Also `tdd` and `verify-before-claiming`.
- `crates/docket-window/src/graph/breadcrumb/jump.rs`: `Jump::prepare` (about line 38) dismisses the menu on every redraw unless the jump button's focus handle is focused; the button's `on_click` (about line 140) focuses it and shows the menu; `on_mouse_down_out` (about line 254) dismisses. `graph.rs:272` also dismisses. The Graph prepares its own keyboard focus when drawn (`graph/batch.rs` around 111-116) and redraws every frame while edge dots move (`graph/motion.rs`). Base tip is a5f7de3.


## Tickets
docket-4kb.23. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- A lead, not a conclusion: something takes focus from the jump button right after the click, so the next redraw's `prepare` closes the menu. Prove or disprove it; do not fix on the guess.
- Reproduce first, as the owner hit it: a window-level input test with a real mouse press and release on the "N of M" button, in an epic that has a Building ticket so the edge dots animate, then advance several frames and redraws. The test must fail on a5f7de3 with the menu gone. If the existing tests' input path cannot reproduce it, find what differs from the real window (press and release as separate events, the pointer position after the click, a focus-follows-pointer or hover handler, the periodic refresh, the motion tick) and add that to the test seam. Tell me if you cannot reproduce it after a serious attempt; do not ship a fix you could not see fail.
- Then fix at the cause. Prefer the menu's open state being owned by its own state machine (open, highlighted, dismissed by Escape, by an outside press, by choosing, by leaving the Graph or changing project) over tying it to which element holds focus on a given frame.
- Tests after the fix: the menu is still open after many frames with dots moving; a click on an entry lands on that epic; Escape, an outside press, switching tab and switching project close it; keyboard open, arrows and Enter still work; focus returns to the button on close.
- Sweep: with the same real-click, many-frames test shape, check the right-click menus (pull request 240), the Approval menu in the ticket reader's bottom bar (238), the project picker from the top bar's Projects button (244) and any other menu built on `kit::menu_panel`. Fix any that close on redraw; list each one checked and its result in the report. The footer's build-limit menu is in an unmerged pull request (docket-4kb.15, another build): do not edit it; tell me what to pass on if the fault class applies.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The Design line below is the launcher's fixed form for a ticket without the design label; here it means nothing about how the menu looks changes. The behaviour changes: it stays open.
- No restyling. If the fix needs a visible change, stop and ask me.


## Scope and boundaries
- Allowed: `crates/docket-window/src/graph/breadcrumb/`, the menu state it uses, other menus only where the sweep finds the same fault, and tests.
- Other builds are running in this crate: the footer (docket-4kb.15) and step cards with pull request details (docket-4kb.17). Stay out of their files; tell me before changing `kit.rs` beyond an additive fix.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-4kb.23 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.23 devserve up`; otherwise use the launch owner docket-jumpmenu. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.23/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and the report (the proven cause, the failing test's output before the fix, the fix, the sweep's list, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.23 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
