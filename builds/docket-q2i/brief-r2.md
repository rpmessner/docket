# Brief: docket-q2i

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-q2i on feat/docket-q2i-standalone-tiles. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-q2i`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-q2i --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-q2i question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-q2i/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-q2i images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-q2i/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-q2i report] ~/dev/utils/docket/builds/docket-q2i/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-q2i as the owner picked (Tiles): on the Board, each no-epic ticket that is building, in review or waiting on the owner gets its own small tile under the No epic tile, with title and ID on the left and its state at the far right; at most three, Needs you first, then "View all N in flight". Done and Backlog stay counts.


## Read first
- `AGENTS.md`; `docket show docket-q2i` in the main checkout `~/dev/utils/docket`.
- `builds/docket-q2i/report.md` there: the design round, its critique, and the picked Tiles pictures (`https://github.com/rpmessner/docket/blob/e87d700aded703666b69ec1b63bd696436c47e43/docket-q2i/<change>/tiles.png?raw=true` for two-658, two-1198, seven-658, seven-1198). Build to those pictures.
- The Board overview and No epic tile code (`crates/docket-window/src/{overview,board}.rs`), the No epic rule near decision 41 in `docs/specs/docket.md`, and how state words and colours are already chosen for lanes and owner waits.


## Tickets
docket-q2i. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd`: a pure selection over the overview's tickets (in flight only, Needs you first, then building, then in review; cap three; count for overflow), tested for none, two, seven and done-only.
- Real state, not fixture labels: building from live builds, in review from open pull requests, Needs you from owner questions, steps and holds, as the rest of the Board decides them.
- Clicking a tile opens that ticket in the reader; "View all N in flight" opens the List filtered to those tickets (or the nearest existing view; say which).
- Rendered window tests (`Request::Shot`) for the four picked changes with the same made-up projects as the round; compare with the pictures. The far Board reuses the overview (docket-21m merged): show one far capture to prove it applies there with no far-specific code.
- Update the No epic rule in `docs/specs/docket.md` to match.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 8231333585d7a0eda8b82ee639f8e8f96e7611d2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner pick Tiles (docket-q-edd907fa57ad822b). Keep the round's fix: tight padding so "View all" fits at 658.
- Discard the round's staged labels; no mock strings in production.


## Scope and boundaries
- Branch `feat/docket-q2i-standalone-tiles` in worktree `~/dev/utils/docket-q2i`, from the integration tip. Commit there; never push or open a pull request.
- Other builds: docket-tn7 (chat buttons), docket-vbl (far approval spec), docket-lqi.11, docket-lqi.14. Ask before touching their files.
- Questions as `[docket-q2i question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-q2i devserve up`; otherwise use the launch owner docket-q2i. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-q2i/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-q2i docket-q-edd907fa57ad822b e0bc5d507b21d32102ea762a886e2c7e4eaef851c107080536d620282ca75ee4 Tiles


## Done when
- `builds/docket-q2i/evidence/manifest.json` lists exactly the four picked changes with before and after captures; the report compares each with its picture and includes the far capture.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-q2i report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
