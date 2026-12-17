# Brief: docket-8i6.2

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-routing on feat/docket-8i6.2-initiative-routing. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-8i6.2`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-8i6.2 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-8i6.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-8i6.2/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-8i6.2 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-8i6.2/report.md, not inside this worktree. Then run `hc send t1fx "[docket-8i6.2 report] ~/dev/utils/docket/builds/docket-8i6.2/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-8i6.2: each notice about a ticket reaches the coordinator of that ticket's initiative (top-level epic), per the spec's routing table, using the scope layer merged in docket-8i6.1.


## Read first
- `AGENTS.md`; `docket show docket-8i6.2` in the main checkout `~/dev/utils/docket`.
- The spec `docs/specs/epic-coordinators.md` (decisions 10, 11, 18 boundary, 19, 22, and the Builder check notes "A move changes future work" and "One actionable destination") and its pack `docs/specs/epic-coordinators.design.md` (Flows), both in the main checkout (untracked there; read them by that path).
- `builds/docket-8i6.1/report.md`: `Repository::initiative(id)`, `Config::initiatives`, `Route::own_address()`, `Config::link_for(root, Some(epic), ...)`.
- Notice delivery today: `crates/docket-core/src/question/delivery.rs`, `crates/docket-window/src/wake.rs` and `wake/` (including `far.rs` if it exists on the base), pull notices (`pulls.rs`), step and report reminders, and the docket-dgp rule that a merged notice never goes to the coordinator that merged.


## Tickets
docket-8i6.2. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the existing fake-Herdr notice and wake tests. Write one failing test per row of the routing table first.
- Keep the existing link and notice machines as the place behaviour lives; declare any new event in their tables (`docket-fsm`).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against cd2a0e83ea0b2d0312e5ce76a422d8fb86b178e0: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Routing: ready, needs your decision, an answered question's fallback pointer, step done and build report reminders go to the ticket's initiative coordinator, else the repo coordinator, else the global coordinator. Approved goes to the repo coordinator (it merges) and to the initiative coordinator only as information. Sent back and advisory check failed go to the initiative coordinator, else repo. Merged goes to the initiative coordinator, else repo, and never to the coordinator that merged. Notices not about a ticket go to the repo coordinator.
- A moved ticket's later notices follow its new initiative; a build already running stays with the coordinator that launched it until retired: use the matching active build's `loop.md` (Tickets, Coordinator, Terminal) verified against Herdr, not a new ticket field.
- An answer to a question whose asker is still running goes straight to the asker, as today.
- One actionable destination per notice; deduplicate by canonical subject. Never send a second actionable copy to a fallback after an uncertain paste.
- Pending delivery when nobody is reachable is docket-8i6.3, not this ticket: keep today's behaviour there.


## Scope and boundaries
- Branch `feat/docket-8i6.2-initiative-routing` in worktree `~/dev/utils/docket-routing`, from the integration tip. Commit there; never push or open a pull request.
- No window layout or copy changes; no skills or dotfiles changes.
- docket-4bo.16 (far approvals, in review) touches `crates/docket-window/src/wake/far.rs` and the far machines code; if you need to change those, ask me first.
- Questions to me as `[docket-8i6.2 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-8i6.2 devserve up`; otherwise use the launch owner docket-routing. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-8i6.2/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Tests for every row of the routing table with a repo coordinator and two scoped ones; A ended falls back to repo; after a move B gets new notices while A's running build keeps its; merged never reaches its merger; a running asker gets its answer directly; unscoped repos behave exactly as before.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; review against the spec; report sent as `[docket-8i6.2 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
