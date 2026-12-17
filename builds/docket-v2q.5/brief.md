# Brief: docket-v2q.5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-farvisual on fix/docket-v2q.5-far-visual-approvals. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-v2q.5`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-v2q.5 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-v2q.5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-v2q.5/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-v2q.5 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-v2q.5/report.md, not inside this worktree. Then run `hc send t1fx "[docket-v2q.5 report] ~/dev/utils/docket/builds/docket-v2q.5/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Fix docket-v2q.5: on another machine's tab, visual approvals look and work like Local — design questions show named options as pictures with before and after and a picker, steps and pull requests show images inline, and images open in the same viewer and compare view. No lists of image links.


## Read first
- `AGENTS.md`; `docket show docket-v2q.5` in the main checkout `~/dev/utils/docket`.
- Local: `questions/design/view.rs` and its grid, `steps/rich.rs`, `evidence.rs`, `viewer.rs`, `viewer/compare.rs`. Far: `machines/view/pull_cards.rs` and the far image transport (ImageRequest/ImageReply), and how far question and step cards render today.
- The far pick path: how a far answer is recorded on the far machine (reviewed far act operations, docket-4bo.12/4bo.15 reports in `builds/`); a design pick is an answer with an option.


## Tickets
docket-v2q.5. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd`: far design question renders Local's picker over far-fetched images; picking records the answer on the far machine through the reviewed operation; a failed image shows Local's placeholder and reason; opening an image opens Local's viewer and compare.
- Reuse Local's views fed by the far image transport; no far-only renderers.
- Rendered window tests (`Request::Shot`) with a fake far machine: design question, step with images, pull request with captures, viewer/compare, failed image, at 658 and 1198 where layout differs — far before, far after, Local as `extra`; at most 8 changes.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 8231333585d7a0eda8b82ee639f8e8f96e7611d2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The owner described it: remote visual approval should be as close to Local and seamless as possible (quote on the ticket).
- Pick authority: an approval made on the far tab is recorded on the far machine; no copying between machines.


## Scope and boundaries
- Branch `fix/docket-v2q.5-far-visual-approvals` in worktree `~/dev/utils/docket-farvisual`, from the integration tip. Commit there; never push or open a pull request.
- Other builds: docket-v2q.3 (far header), docket-v2q.2 and docket-tn7 and docket-v2q.1 (published far view changes, not merged), docket-vbl (signed far pull approval — leave pull request Approve itself alone). Expect merges in machines/view.
- Questions as `[docket-v2q.5 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-v2q.5 devserve up`; otherwise use the launch owner docket-farvisual. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-v2q.5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Specified: the owner described the look
> there' s a lot of visual gaps between the remote & local visual approval, lots of links to images & whatnot, i'd like for them to be a lot closer & seamless

## Done when
- `builds/docket-v2q.5/evidence/manifest.json` lists at most 8 changes with before, after and Local as `extra`; the report compares far with Local per change.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-v2q.5 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
