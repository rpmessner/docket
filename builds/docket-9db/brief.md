# Brief: docket-9db

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macroutine on docs/docket-9db-mac-routine. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-9db`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-9db --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-9db question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-9db/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-9db images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-9db/report.md, not inside this worktree. Then run `hc send t1fx "[docket-9db report] ~/dev/utils/docket/builds/docket-9db/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Draft docket-9db: a written routine, for the owner to approve before anyone follows it, for (1) running Mac-specific docket, dotfiles and skills checks on work_mac and getting results back here, and (2) carrying applicable skills and dotfiles fixes into the separate repos work_mac uses, without overwriting what is work-specific there. Output is a draft spec plus one round of questions; nothing is built or run on the Mac.


## Read first
- `AGENTS.md`; `docket show docket-9db`, `docket show docket-lqi`, `docket show docket-e7x` in the main checkout `~/dev/utils/docket`, including their Notes (owner-chat instructions of 2026-12-16 about Mac asks and the demo-only project).
- `docs/specs/macos.md` and `docs/specs/epic-coordinators.md` (one coordinator per scope; the routine must say who owns each repo per machine).
- This session's Mac practice, as recorded in `builds/docket-lqi.5/` (reports r3 and r4, loop.md) and `builds/docket-dnc.11/loop.md`: the docket coordinator on work_mac runs docket's own Mac scripts with isolated installs and made-up data, reports to this PC's coordinator by `hc send`, and the owner does only hand-only steps.
- The `dispatch` skill (`~/.agents/skills/dispatch/`) for how asks, steps, holds and reports work today; the `tight-spec` skill's spec shape and builder check.


## Tickets
docket-9db. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tight-spec` (spec shape, scope traps, builder check) and `writing-for-people`. No code and no tests.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a1f600556c49e212c5ca2f5e350bfed732de1907: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The owner approves the routine before anyone follows it.
- Public repo: no work repo names, account names, host names, home paths or ticket contents from work_mac in anything written here; refer to the machine only as `work_mac`.
- An agent on work_mac may run only docket's own Mac scripts and tests in its docket checkout, with made-up data, driving only Docket's windows and the terminal for focus; no captures or Mac details leave the Mac; the owner does only hand-only steps (owner decision this week). The routine builds on that; widening it is a question for the owner.
- work_mac's foreman repos are out of scope (docket-q-954f00582d83671d).
- Mac asks to the owner are phrased only in terms of what he can see there.


## Scope and boundaries
- Branch `docs/docket-9db-mac-routine` in worktree `~/dev/utils/docket-macroutine`, from the integration tip. Write only `docs/specs/mac-routine.md` (or a section in `docs/specs/macos.md` if you judge that clearer; say which). Commit there; never push or open a pull request.
- Read-only everywhere else, including `~/dev/utils/skills` and `~/dev/dotfiles`. Never contact work_mac or send to any terminal other than me.
- Questions: collect every decision only the owner can make into one numbered round with a recommendation each, and send it to me as `[docket-9db question] PATH` (a file in your worktree); I file it. Wait for the answers, then finish the draft.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-9db devserve up`; otherwise use the launch owner docket-macroutine. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-9db/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The draft covers every item under Touches in the ticket, with a state table for a Mac check request (requested, running, reported, failed, abandoned) and who acts at each step; the builder check passes; the dry run in How to check is written as exact steps.
- Report sent as `[docket-9db report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
