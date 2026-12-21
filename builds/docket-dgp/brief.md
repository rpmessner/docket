# Brief: docket-dgp

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-mergednotice on fix/docket-dgp-merged-notice. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-dgp`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-dgp --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-dgp question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-dgp/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-dgp images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-dgp/report.md, not inside this worktree. Then run `hc send t1fx "[docket-dgp report] ~/dev/utils/docket/builds/docket-dgp/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Stop the `[docket] <repo> #N is merged` line reaching the coordinator that did the merge. Pull request 258 suppresses it only while that coordinator still holds the ticket on the pull request; closing out releases the hold within seconds of the merge, so the line arrived anyway for pull requests 260 and 261 on 2026-12-16.


## Read first
- `AGENTS.md`; `docket show docket-dgp` in the main checkout `~/dev/utils/docket`.
- Pull request 258's change: the merged and closed notices in `crates/docket-core/src/question/delivery.rs`, the suppression in `crates/docket-window/src/wake.rs` and `crates/docket-window/src/pulls*`, and its tests in `crates/docket-window/src/input_tests/wake.rs`. `builds/docket-79v.3/report.md` in the main checkout names this gap as a known cost. Base tip is ae1aa94.
- How holds are stored and released (`docket hold`, `docket release`, and `closeout.py retire`, which releases the hold and closes the ticket).
- The `tdd` skill.


## Tickets
docket-dgp. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Tests first, failing on the base: the coordinator holds a ticket on a pull request; the pull request merges; the hold is released (and the ticket closed) before the window's next read sees the merge; no merged line is sent to that coordinator.
- Still notified: a merge of a pull request nobody held; a merge of a pull request held by a different session than the route's coordinator; a pull request closed without merging (check what 258 does for that and keep it).
- Design it so the window remembers who held the ticket on that pull request from its last read before the merge, not by widening what counts as a hold. Keep the memory in the window's own state unless the tests show a restart between hold and merge matters; if it does, say so in the report and do not add a file without telling me first.
- Two-way timing: the window may see the merge first and the release second, or the release first. Cover both orders.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ae1aa94c31134a0e16d5f4f6f2ac4f62d0edcc5d: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The coordinator that merged does not need the line; everyone else still gets it.
- No change to notice wording.


## Scope and boundaries
- Allowed: the notice suppression and its tests. Another build (`../docket-checks`, check classification in `pulls/forge/row.rs`) is running; do not touch that file.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data and scratch stores only. Do not send test notices to real terminals. If a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-dgp question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-dgp devserve up`; otherwise use the launch owner docket-mergednotice. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-dgp/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and a short report (what changed, the tests, Not verified) is sent as `[docket-dgp report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
