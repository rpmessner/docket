# Brief: docket-yqz

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-readme on docs/docket-yqz-readme. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-yqz`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-yqz --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-yqz question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-yqz/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-yqz images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-yqz/report.md, not inside this worktree. Then run `hc send t1fx "[docket-yqz report] ~/dev/utils/docket/builds/docket-yqz/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Bring `README.md` up to date for the closed look pass (epic docket-4kb) and the Inbox, so a reader of the README finds what the window now shows. The owner asked to close the finished epic; the house rule is that the README is updated when an epic closes.


## Read first
- `AGENTS.md`; `docket show docket-4kb` and its closed children (`docket ls --json`, parent docket-4kb) in the main checkout `~/dev/utils/docket`, with each child's `builds/<id>/pr.md` there for what changed and how the owner was told to try it. Also `builds/docket-y88/pr.md` and `builds/docket-y88/spec.md` (the Inbox, merged in pull request 254).
- `README.md` (814 lines), the window section from about line 50 to 160. The `writing-for-people` skill.
- The code is the authority for every label you write: check each control name, tab name and key in `crates/docket-window/src` before naming it.


## Tickets
docket-yqz. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- No tests to write. Method: list every statement in the README's window section that names a control, tab, key or behaviour; check each against the code at the tip; fix the false ones; add what is missing. Known gaps to start from, not a complete list: the Decisions tabs now begin with **Inbox** (and `docket message new|ls|show` exists); text buttons that became icon buttons (for example Focus tickets / Show decisions); the Board, Timeline and Graph top controls as redesigned; Pull requests ordered with the ones you can act on first; the footer's stalled count and where it leads; the divider (no highlight, cursor only; F6 still shows the frame); the copy-number control.
- Keep the README's existing voice and structure. Change only what is wrong or missing; no reorganising, no new sections beyond one short one for the Inbox and the `docket message` command if the CLI section lists commands.
- Every claim must be true at the tip. If the README promises something the window does not do, tell me in the report rather than deleting silently.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against c97e4ad283d778c0daca5cf33da11e0f904546dd: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The Design line below is the launcher's fixed form: documentation only.
- No screenshots are added to the README.


## Scope and boundaries
- Allowed: `README.md` only. If `docs/` has a statement that is now false, list it in the report; do not edit it.
- Running beside you: the ticket form (docket-79v.1), which edits only the README's ticket form passage; stay out of that passage.
- Public repository: no private data, no machine names, no personal names.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-yqz question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-yqz devserve up`; otherwise use the launch owner docket-readme. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-yqz/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and the report (a table of each README statement changed or added with the file and line in the code that supports it, anything false you found outside the README, Not verified) is sent as `[docket-yqz report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
