# Brief: docket-m2k

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-inreview on fix/docket-m2k-in-review-pickup. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-m2k`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-m2k --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-m2k question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-m2k/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-m2k images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-m2k/report.md, not inside this worktree. Then run `hc send t1fx "[docket-m2k report] /home/rpmessner/dev/utils/docket/builds/docket-m2k/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Approved work whose branch already has an open pull request reads `in_review` in `docket ready --go --json` and stays out of `docket capacity --json` `next`, so a coordinator reading only the queue does not launch a second build for finished work. Today `docket stalled --json` says in_review for it while `ready --go` says `unclaimed` and capacity lists it under `next`.


## Read first
- `AGENTS.md`; `tickets/docket-m2k.md` in this worktree.
- How `stalled` decides in_review (find it and reuse it; do not write a second rule), the pickup computation behind `ready --go --json`, and `capacity` (`next`, `excluded`). Start from `crates/docket-cli/src/` (`ready`, `stalled`, `capacity`) and the core modules they call.
- `docs/specs/docket.md` and `docs/specs/work-approval.md` for the pickup values, and the tests that pin them.
- An unmerged change adds another pickup value, `needs_design` (pull request 186, branch `origin/feat/docket-2jf-design-dispatch`): read how it added a value and an `excluded` count so yours fits beside it; do not merge it.
- Skills: `tdd`, `principles`.


## Tickets
docket-m2k. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Command-line tests in scratch repos with the fake GitHub the pull tests already use: an approved ticket with no build terminal and an open pull request on its branch reads `in_review` and is absent from capacity `next`; merged or closed returns it to its normal state; a ticket with a live build terminal is unchanged.
- One source of truth: `stalled` and `ready --go` must agree for every case in a shared table test.
- No cache or no network: fall back to today's answer. A ticket must never be hidden by a failed read; test it.
- Plain `docket ready` (the human list): say how such a ticket should read there and keep it consistent.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against c2ec924e8316dff29ef890cbcac38eb87303b69b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The value is `in_review`. Capacity counts it under `excluded.in_review`.
- A pull request is matched to a ticket as `stalled` does today.


## Scope and boundaries
- Allowed: the ready, capacity and stalled code in `crates/docket-core` and `crates/docket-cli`, their tests, the two spec files for the new value.
- The window reads pickup values: find every match on them in `crates/docket-window` and handle the new value explicitly (shown as today's in-review state, no new visible element). If anything visible would change, stop and send `[docket-m2k question]`.
- The skills scripts (`go-state.py`, the stop check) read these values and live in another repo: do not edit them. List in your report, for the skills coordinator, exactly what changed in each JSON shape.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Test data files are `.txt` or Rust. Never run owner flags from your shell; scratch setup lives inside tests.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-m2k devserve up`; otherwise use the launch owner docket-inreview. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-m2k/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The tests above pass, `stalled` and `ready --go` agree in the shared table, the gate exits 0, and the report has the JSON changes for the skills coordinator.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
