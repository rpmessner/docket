# Brief: docket-pp0

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-localterms on fix/docket-pp0-local-terminals. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-pp0`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-pp0 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-pp0 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-pp0/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-pp0 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-pp0/report.md, not inside this worktree. Then run `hc send t1fx "[docket-pp0 report] ~/dev/utils/docket/builds/docket-pp0/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Bring the fix from pull request 267 (opened against main by the owner's Mac session) to the integration branch: the Herdr snapshot reads only this machine's terminals. With a peer machine connected, `hc ls` lists the peer's terminals too (addresses qualified as `machine/tN`); querying each spent the snapshot's 250 ms budget, so docket reported Herdr as unavailable, and a peer's global coordinator counted as global coverage here.


## Read first
- `AGENTS.md`; `docket show docket-pp0` in the main checkout `~/dev/utils/docket`.
- The change itself: `gh pr diff 267 --repo rpmessner/docket` (two files: `crates/docket-core/src/herdr.rs` adds `Listing::local_terminals` and uses it in both loops; `crates/docket-cli/tests/tests/coordinators.rs` adds `remote_terminals_are_never_queried_or_counted_as_global_coverage` and a `project` helper that warms the fake hc). Read it; do not fetch or check out its branch.
- The integration branch's `crates/docket-core/src/herdr.rs` (both `for entry in listing.terminals` loops, near lines 223 and 278) and its CLI tests. Base tip is 75fe1c4.
- The `tdd` skill.


## Tickets
docket-pp0. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Port the test first and see it fail on the base, then port the filter. Adapt to how the integration branch's code and tests are laid out; do not copy anything else from main.
- Check every other place on this branch that iterates `hc ls` results (`rg -n "terminals" crates/docket-core/src crates/docket-window/src`) and say in the report whether each needs the same filter; change only those that read live state for this machine, and test each one you change.
- Machine-qualified addresses that this machine legitimately uses (Focus on a far coordinator, `machines/`) must keep working: show it with their existing tests.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 75fe1c4d00e4e142cb0870549e49fe04338ab02a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Same rule as 267: an address containing `/` belongs to another machine and is neither queried nor counted here.


## Scope and boundaries
- Allowed: `herdr.rs`, any other live-state reader you show needs it, and their tests.
- Other builds are running in `crates/docket-window/src/machines/` and `crates/docket-core/src/remote/` (docket-4bo.16) and the macOS code; stay out of them.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Do not touch pull request 267 or its branch. Fake `hc` only. If a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-pp0 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-pp0 devserve up`; otherwise use the launch owner docket-localterms. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-pp0/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and a short report (what changed, the other readers checked, the tests, Not verified) is sent as `[docket-pp0 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
