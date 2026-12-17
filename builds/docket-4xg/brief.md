# Brief: docket-4xg

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-specified on fix/docket-4xg-specified-check. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4xg`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4xg --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4xg question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4xg/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4xg images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4xg/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4xg report] ~/dev/utils/docket/builds/docket-4xg/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Fix docket-4xg: `docket pull check-body` and the Pull requests screen accept a pull request for a ticket whose look the owner described in words (visual = specified, no design label), so docket-21m can publish.


## Read first
- `AGENTS.md`; `docket show docket-4xg` in the main checkout `~/dev/utils/docket`.
- `crates/docket-core/src/design_review.rs`, `design_review/verify.rs` (`check_body`), `design_review/tests.rs`; how `Visual::Specified` is stored on tickets (`work_approval.rs`).
- The caller: `~/.agents/skills/dispatch/scripts/closeout.py` (`check_posted_body`, `check_publish`) and `test_closeout.py` `test_specified_manifest`: the body shape it already produces for Specified tickets. Read only; do not edit skills.
- The real failing body: `~/dev/utils/docket/builds/docket-21m/pr.md` with its manifest. Refusal seen: "design ticket: missing; Specified:: Design: unexpected; docket-21m/<name>: Evidence: unapproved name in" for all 22 changes.


## Tickets
docket-4xg. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at `check_body` (core) and the CLI `pull check-body --json`: first a failing test reproducing the 21m refusal with a specified ticket; then passing.
- Keep the strictness: a row whose change is not on a Visual change line fails; a Specified Design line for a ticket that is not specified (or carries the design label) fails; picked-option design checks unchanged.
- Use `verify-merge` if you touch anything in its scope (question approval or merge policy); you likely should not.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ae26861516cef16de0510fc1a3493e22f52cee38: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- For a specified ticket the approved changes are exactly the body's `Visual change: TICKET/NAME:` lines for that ticket; Before/After rows must match them.
- The screen's verdict and `check-body` stay the same code path.


## Scope and boundaries
- Branch `fix/docket-4xg-specified-check` in worktree `~/dev/utils/docket-specified`, from the integration tip. Commit there; never push or open a pull request.
- Leave skills, closeout and ticket fields alone. Other builds: docket-tn7 (window, machines/), docket-qd0 (pull show JSON). Ask before touching their files.
- Questions as `[docket-4xg question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4xg devserve up`; otherwise use the launch owner docket-specified. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4xg/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- From your worktree, `docket pull check-body` built from your branch on docket-21m's body (`cargo run -p docket-cli -- pull check-body ~/dev/utils/docket/builds/docket-21m/pr.md BASE HEAD docket-21m --json`, base and head from the `Captured:` line, run with the main checkout as cwd if it needs the store) gives no gaps; paste the output.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-4xg report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
