# Brief: docket-su5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-tabs on fix/docket-su5-decision-tabs. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-su5`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-su5 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-su5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-su5/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-su5 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-su5/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-su5 report] /home/rpmessner/dev/utils/docket/builds/docket-su5/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-su5: the Decisions tabs (Questions, Your steps, Pull requests, Work approvals, Answered) are drawn exactly like the ticket tabs (Board, List, Graph, Timeline, Backlog), with each count in a chip as now, and the "Coordinator: NAME" button in the bottom bar always shows its whole label. The owner picked "Same tabs".


## Read first
- `AGENTS.md`; the ticket (`docket show docket-su5` in the main checkout `/home/rpmessner/dev/utils/docket`).
- The approved pictures: `/home/rpmessner/dev/utils/docket-assets/docket-su5/<change>/same.png` for questions, steps, pulls, work, answered, narrow, history, and the mockup report `builds/docket-su5/report.md` in the main checkout: it names the cause of both defects (`view/panes.rs::tab` overrides the five labels to 28 px pills; `view.rs::footer` and `connection.rs::connection_controls` let a centred, truncated label start outside the clipping edge, and the 32 px button fills a 32 px bar).


## Tickets
docket-su5. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with headless window tests: the Decisions tab row uses the shared tab style at 658 and 1198 (selected surface joined to the pane, same height and text size as the ticket row); the coordinator button's label bounds lie inside the bar at 240, 260, 280, 658 and 1198 logical widths with a short and a long project name; a long name is shortened in the middle and the word "Coordinator" is never cut.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for each of the seven change names, `before.png` (this worktree's base, same fixture and width) and `after.png`, offscreen with made-up data, cropped to the tab row and bottom bar as the mockups were, under `builds/docket-su5/evidence/<change>/` in the main checkout; every file unique; none identical to a mockup. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 86b7fa1461e1aaced386c443807f9809827cf7df: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Same tabs" (docket-q-749b78c269124768): chips for counts, not inline numbers. At the default split fewer tabs fit and the rest sit behind the existing arrow with its hidden count; that is accepted.
- Tab order, names, counts, what the count badge caps at, and behaviour do not change. The mockup showed "12" literally; production's shared badge caps at 9+ and that stays.
- The button is a non-shrinking 24 px control with side padding as in the picture; the project name is shortened in the middle when space runs out.


## Scope and boundaries
- Allowed: `crates/docket-window/src/view/panes.rs`, `view.rs` (footer), `connection.rs`, the shared tab and button helpers they call if the fix belongs there, tests and capture fixtures.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-su5 devserve up`; otherwise use the launch owner docket-tabs. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-su5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-su5 docket-q-749b78c269124768 e473957349ae9b01cbc7a04e23dab83f85dbcccc9257f4e62a87e5b011d3ad29 Same tabs


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the seven pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-su5 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
