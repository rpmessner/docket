# Brief: docket-d2i

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-dec42 on docs/docket-d2i-decision-42. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-d2i --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-d2i question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-d2i/report.md, not inside this worktree. Then run `hc send t1fx "[docket-d2i report] /home/rpmessner/dev/utils/docket/builds/docket-d2i/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Spec decision 42 in `docs/specs/docket.md` says accurately who decided what. Nothing else in the spec changes.


## Read first
- `tickets/docket-d2i.md` in this worktree.
- `docs/specs/docket.md`, decision 42 (starts "42. (owner, 2026-12-14, docket-q-8180f93acef67b81) Keep decisions outside the tracked tree.").
- Run `docket question show docket-q-8180f93acef67b81 --json` in /home/rpmessner/dev/utils/docket (read-only) to see exactly what the owner was asked and what he answered.


## Tickets
docket-d2i. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
No tdd seam: text only. `writing-for-people` for the wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1904e49e6443b505d673bfee2fac018b889a998f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The handover record says: the owner decided to keep decisions outside the tracked tree; placing them in the clone's Git folder (`<git common dir>/docket/`) rather than the user data folder was the coordinator's call. Check this against the question record. If the record shows the owner did choose the location, change nothing, and say so in the report.
- Keep the attribution short, in the style of the neighbouring decisions (for example "(owner, ...)" for his part and one clause naming the coordinator's part). Do not renumber or reflow other decisions.


## Scope and boundaries
- Allowed: `docs/specs/docket.md`, decision 42 only. No code. Protected files untouched. Product text says owner, never a personal name.
- The ticket file in this worktree is already the right version. Do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-d2i devserve up`; otherwise use the launch owner docket-dec42. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-d2i/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Decision 42 states who chose which part, matching the question record; `git diff` touches only that decision.
- `scripts/guard-text.sh` and `docket check` pass (run the full `RUST_TEST_THREADS=4 scripts/gate.sh` if the commit hook requires it).

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
