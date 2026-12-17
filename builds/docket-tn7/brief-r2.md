# Brief: docket-tn7

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-chatabout on feat/docket-tn7-chat-about. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-tn7`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-tn7 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-tn7 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-tn7/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-tn7 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-tn7/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-tn7 report] ~/dev/utils/docket/builds/docket-tn7/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-tn7 as the owner picked (Inline): a "Chat about this" button in the action row of a ticket in the reader, a question card, a step and a pull request card. It starts a chat briefed on that one ticket in the repo's Herdr space (on the machine that runs the repo) and focuses it; once a chat exists the button reads "Open chat" with Live or Idle and focuses the same chat.


## Read first
- `AGENTS.md`; `docket show docket-tn7` in the main checkout `~/dev/utils/docket` (including its Notes).
- `builds/docket-tn7/report.md` there: the design round with the picked Inline pictures (Image lines) for reader-658, reader-1198, question-1198, step-1198, pull-1198, starting-658, failed-658. Build to those pictures.
- Paired sessions and remote Focus (pull requests 278 and 284), the shared busy button (docket-4kb.13), and how ticket labels are read for builds ('claimed, nothing running', capacity, stalled counts).


## Tickets
docket-tn7. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with a fake launcher and fake Herdr: first press starts one chat labelled `role=issue-chat` `ticket=<id>` in the repo's space and focuses it; a second press focuses the same one (never two, including a double press while starting); Herdr down shows "Chat didn't start. Herdr is offline. Start Herdr and try again." and changes nothing; a far project routes to that machine through the reviewed remote path.
- A `role=issue-chat` terminal with a ticket label is never counted as a build anywhere docket reads ticket labels ('claimed, nothing running', capacity, stalled, Building counts). Test each reader.
- Rendered window tests (`Request::Shot`) for the seven pictured changes; compare with the pictures.
- Any new state goes in its machine table (`docket-fsm`).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ae26861516cef16de0510fc1a3493e22f52cee38: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner pick: Inline (docket-q-8ea5a646d4819f57). Wording as pictured.
- The launcher is the skills repo's issue-chat launcher, sk-s2a, not yet built. Call it through one function with the contract you need; until it exists the action fails closed with a clear message (no fallback to the owner chat). Put the exact contract in the report so sk-s2a can match it.
- The issue chat never launches, steers or interrupts builds; docket stores nothing about it in Herdr beyond the labels.


## Scope and boundaries
- Branch `feat/docket-tn7-chat-about` in worktree `~/dev/utils/docket-chatabout`, from the integration tip. Commit there; never push or open a pull request.
- Other builds: docket-21m (far tab, `machines/`), docket-fk5 (footer second line), docket-lqi.11, docket-qd0. Ask me before touching their files.
- Never start a real chat or coordinator.
- Questions to me as `[docket-tn7 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-tn7 devserve up`; otherwise use the launch owner docket-chatabout. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-tn7/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-tn7 docket-q-8ea5a646d4819f57 2418ecd927545a07df8e19f2a43b81c09f5a5f604f3ccd2a805b02675e1d9226 Inline


## Done when
- `builds/docket-tn7/evidence/manifest.json` lists exactly the seven picked changes with before and after captures; the report compares each with its picture.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-tn7 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
