# Brief: docket-2ht.3

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-updateschedule on feat/docket-2ht.3-update-schedule. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-2ht.3`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-2ht.3 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-2ht.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-2ht.3/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-2ht.3 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-2ht.3/report.md, not inside this worktree. Then run `hc send t2j6 "[docket-2ht.3 report] ~/dev/utils/docket/builds/docket-2ht.3/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-2ht.3: an enrolled machine's updater checks the desktop's install receipt at login, wake, reconnect and every five minutes while online, over the existing viewer-to-desktop Herdr route, with no window running, and hands a verified newer revision to the updater core.


## Read first
- `AGENTS.md`; `docket show docket-2ht.3` in the main checkout `~/dev/utils/docket` (body and notes).
- `docs/specs/bootstrap.md` on the integration branch, decisions 5–7 and the state table (merged in pull requests 303 and 317). A running window relaunches only on the owner's click; this ticket never relaunches a window.
- Already merged and yours to build on: install receipt (docket-2ht.1, PR 323: `docket install-receipt`, generation and source_sha), local updater core (docket-2ht.2, PR 320: the Rust transition table, stage/verify/activate, rollback), enrollment (docket-2ht.4, PR 325: `scripts/enrollment.py`, `scripts/managed.py`, `scripts/bootstrap --enroll/--check/--revoke/--remove`). Read builds/docket-2ht.4/report.md "Integration and work_mac".
- Paired components (docket-2ht.5) is in review, not merged: don't depend on its files.


## Tickets
docket-2ht.3. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `principles` → state-machine-skeleton: the schedule's triggers and the receipt check are rows in the existing updater table (or a small table beside it), with a pure step returning effects; no ad-hoc flags.
- `tdd` at the existing updater fixtures and `scripts/updater_checks.py`: newer, same, older, replayed and malformed receipts; an unknown receipt version stops activation and reports an incompatible updater; offline catch-up across two installs converges on the latest receipt, not every missed merge.
- `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 0637515624daacc97c6b4b5fc60be49021782ebe: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Register the schedule only through `enrollment.grant(update_root())`; withdraw the OS job when the grant is absent; start a fresh worker per token (coordinator, 2026-12-17).
- User-level jobs only, no root: systemd user timer plus login/resume hooks on Linux; a LaunchAgent on the Mac. Install and remove them through the enrollment commands.
- Pin the enrolled desktop and the official source. Accept only a newer generation. Verify the SHA is in published integration history. Take no commands, URLs or paths from the receipt.
- Offline or desktop unreachable: keep the last working version; no error noise beyond the updater's status.


## Scope and boundaries
- Branch `feat/docket-2ht.3-update-schedule` in worktree `~/dev/utils/docket-updateschedule`, from the current integration tip. Never push or open a pull request.
- Don't install a real OS job on this desktop or any Mac: tests use scratch homes and fakes. No live Herdr route calls to other machines.
- Leave the update indicator's look (docket-iim) alone.
- Questions as `[docket-2ht.3 question] ...` with `hc send t2j6`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-2ht.3 devserve up`; otherwise use the launch owner docket-updateschedule. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-2ht.3/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0, run once. If it fails with OS error 11 (threads), tell me before rerunning.
- Report sent as `[docket-2ht.3 report] PATH`, with what the owner would try on work_mac later.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-2ht.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-updateschedule. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
