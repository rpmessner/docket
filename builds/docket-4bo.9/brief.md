# Brief: docket-4bo.9

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-remotespec on docs/docket-4bo.9-remote-spec. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.9 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.9 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-4bo.9/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.9 report] /home/rpmessner/dev/utils/docket/builds/docket-4bo.9/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Write the spec for the remote side of the docket window: one window with a top-level switch between Local and each remote machine, reading and acting on the far machine's docket only through Herdr machine connections. The owner tried the read-only prototype against the real far checkout on 2026-12-14 and answered "Yes: fast enough, build the real thing this way". This ticket writes the spec and proposes the build slices. No code.


## Read first
- `AGENTS.md` and `tickets/docket-4bo.9.md` in this worktree.
- `tickets/docket-4bo.md` (all decisions and notes) and the closed children `tickets/docket-4bo.1.md` to `docket-4bo.8.md`, with their reports under `builds/docket-4bo.*/` where present (the prototype's report and timings are in `builds/docket-4bo.6/`).
- `docs/specs/docket.md`: how decisions are numbered and worded; the sections on questions, steps, Go, build limits, pull request approval and the top bar (decision 44).
- The prototype: `crates/` example `farview` and whatever it added for far reads.
- `tickets/docket-ftn.md` (setting a machine up is local to that machine) and `tickets/docket-mko.md` (parked projects) so the spec does not contradict them.


## Tickets
docket-4bo.9. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tight-spec` for the spec itself; `principles` → state-machine-skeleton for the link states and the action states (states, events, guards, effects as tables); `design-pack` only if a diagram makes a flow clearer; `writing-for-people` for the prose. No tests: no code changes.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 84a68886a6689feb1aeccfa727985e47fe477d0b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Everything recorded under "Decisions so far" and the dated owner notes on `docket-4bo`: window runs where the owner sits; one window with a Local / machine switch (this replaced one window per machine); only through Herdr machine connections; full parity as the destination; commands only, a snapshot on a timer and after each action; each owner action is one command carrying the version reviewed and its own id, never sent twice; drafts stay on this machine; "Sent, not confirmed"; the not-connected state with Retry; far coordinators run on the far machine and Focus shows their terminal in this Herdr; the window never starts the far Herdr.
- From the owner's trial: he saw a pull request row and could not tell whether it came from this machine or the far one, and an empty Go tab looked broken ("there are no go questions"). The spec must say how every screen shows which machine it is reading; what is the same from both machines (pull requests come from GitHub) and what is per machine (Go marks, questions, steps, build limits); and what each empty state says.
- The reverse direction (a window on the far machine reading this one) is out of scope. The macOS window is parked.
- Anything you need that is not decided: write it as a proposal, mark it as needing the owner, and list it as a question with a recommendation in the report. Do not present a proposal as a decision.


## Scope and boundaries
- Allowed: `docs/specs/` only (a section in `docs/specs/docket.md` or a new `docs/specs/remote.md` linked from it; say which and why). Nothing under `crates/`, no README change, no ticket edits: propose tickets in the report and the coordinator files them.
- This repo is public. The far machine is called `work_mac` and nothing else; no host names, account names, paths under a home folder, or far repo names other than this repo.
- No heavy commands are needed. If you run the gate at the end, run it once, `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh`. Do not open windows. Do not run anything on the far machine.
- The ticket file in this worktree is already the right version.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.9 devserve up`; otherwise use the launch owner docket-remotespec. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.9/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The spec is written with numbered decisions, each traced to an owner decision (ticket or question id) or marked "proposal".
- State tables for the link (connected, refreshing, stale, not connected, far docket missing or too old) and for an owner action (draft, sent, confirmed, not confirmed, refused, changed underneath).
- The far command surface is specified: the snapshot command and each owner action, their JSON, versions, action ids, and what the far side refuses.
- Each screen's machine labelling and empty states are specified.
- The report has: open questions for the owner with a recommendation each; proposed build slices in order, each one something the owner can try on his screen, with blockers; what was left out and why.
- The text guard passes for the changed docs (`scripts/gate.sh` or the docs part of it, exit 0).

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
