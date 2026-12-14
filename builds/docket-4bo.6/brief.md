# Brief: docket-4bo.6

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-farview on feat/docket-4bo.6-remote-readonly. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.6 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.6 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-4bo.6/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.6 report] /home/rpmessner/dev/utils/docket/builds/docket-4bo.6/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The owner can open a docket window on this machine that shows the far machine `work_mac`: its Go tab, Questions and Pull requests, read-only, fetched through Herdr's bounded far commands. He uses it for real and says whether it feels fast enough to decide in. Every refresh is timed and the timings are recorded. This is a prototype that answers a question (ticket docket-4bo.6); it is not the finished remote window.


## Read first
- `AGENTS.md` in this worktree (gate, state machines, scratch windows).
- `tickets/docket-4bo.md` (the plan and every decision so far) and `tickets/docket-4bo.6.md`.
- `/home/rpmessner/dev/utils/docket/builds/docket-4bo.1/report.md`: what Herdr machine connections give (note: `hc exec --json` exits 0 and puts the command's code, base64 stdout and `timed_out` in the JSON; check both layers).
- `/home/rpmessner/dev/utils/docket/builds/docket-4bo.2/report.md`: where the window assumes a local checkout, and which headless commands cover which view. It names `Model::read`, `QuestionFeed::read`, `Shell::install` and `set_questions` in `crates/docket-window` as the natural snapshot producers and consumers. Those names come from the report, written at an earlier commit: confirm them in the code at your base before relying on them.
- `docs/specs/docket.md` for the Go tab, Questions and Pull requests as they are specified today.
- Run `docket --skill` once for the command surface.


## Tickets
docket-4bo.6. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `prototype`: this is a throwaway that answers one question. Build the least that lets the owner judge speed honestly.
- `tdd` at one seam: the far reader (command in, parsed snapshot or explicit failure out) behind a transport you can fake. Tests use the fake only. No test may call live Herdr, the far machine or the real user config.
- `principles` (do not over-abstract: do not build the general remote boundary the report describes; that is later work).
- `ui-patterns` for the stale and failed-refresh states; `ux-critique` on your captures.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 2da1015206a2d5bdc592a6b3d8db8ce732cb1128: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Transport (docket-4bo.3, owner): commands only. A snapshot on a timer and on demand through `hc exec --on work_mac --json -- docket ...`. No long-lived far process, no stream, no far file watch.
- Naming (docket-4bo.8, owner): the machine is chosen with `--machine NAME`, a name from Herdr's machine list. A remote window shows that name plainly so it cannot be mistaken for the local one.
- Read-only: the prototype sends no owner action. Answer, Approve, Go, hold, step and build-limit controls are absent or visibly off in the remote window. Nothing is written on the far machine: no installs, no config, no ticket or store writes, no far file writes.
- Use only what the docket already installed on `work_mac` answers (`docket 0.1.0` at the time of writing: check `docket --version` and `docket help` there). If a view cannot be filled from existing far commands, show what can be shown, and list the missing far command and its needed output shape in the report. Do not install a newer docket on the Mac; the coordinator does that after the owner agrees.
- Fact, checked 2026-12-14: `work_mac` is connected; it has `hc`, `herdr-app` and `docket` on the login PATH; it has no docket config file; one docket repo was found there (its own clone of docket) with an empty Go queue. Real far data may therefore be thin. If the far side has too little to judge with, say so in a question to the coordinator rather than inventing far data on the Mac.
- Timing: measure each far command per refresh (wall time on this machine, and the far `ms` from `hc exec --json`), keep the samples, and show the last refresh's duration and the snapshot's age in the window. Earlier measurement: a far `docket ready` about 105 ms, a far file read about 7 ms.
- Link down or far Herdr unreachable: keep the last snapshot, mark it with its age and the reason. Do no more than that; the rules for this are docket-4bo.4, undecided.
- The window is opened either as the real window behind the `--machine` flag or as a separate small window: choose the cheaper one and say why. Local windows must behave exactly as today when the flag is absent.


## Scope and boundaries
- Allowed: `crates/` in this worktree, a README note, tests. Product text says owner, never a personal name.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines: split, never allow. Commit hooks must pass; never use `--no-verify`.
- The repo is public. Never put the Mac's user name, host name, address, far paths or anything read from its work repos into a tracked file, a commit message or a capture meant for a pull request. Refer to it only as `work_mac`. Captures that show real far data stay under the evidence folder below, which is git-ignored.
- Sibling build running now: docket-dnc.37.10 (worktree `docket-boardmap`) is changing the Board, the Graph map and control code. Keep your edits away from those where you can; expect a merge.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive or capture the owner's own window, and never read or write his real config or data folders from a test. Note the tension: a scratch window with a changed `XDG_RUNTIME_DIR` cannot reach Herdr, and `hc` must never run with it changed. Isolate config, data and state folders only for a live far check, or ask the coordinator if that is not enough.
- The ticket files in this worktree are already the right version. Do not copy ticket files from anywhere else.
- Run the gate as `RUST_TEST_THREADS=4 scripts/gate.sh` with nothing else set.
- Save captures under `/home/rpmessner/dev/utils/docket/builds/docket-4bo.6/evidence/`, not under `target/`.


## Browser checks
None. This is a native window; use scratch windows as above.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.6 devserve up`; otherwise use the launch owner docket-farview. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.6/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- One command the owner can run on this machine opens the remote view of `work_mac` (give the exact command with absolute paths, built from this worktree), and it shows the far Go tab, Questions and Pull requests read-only with the machine name visible.
- No control in the remote view can send an owner action; a test shows this.
- Each refresh's timings are recorded to a file the report names, and the report has a table from at least 20 real refreshes against `work_mac`: per far command, median and worst, plus the whole-refresh median and worst, and how many far commands one refresh costs.
- With the link unavailable (simulate with the fake transport in a test; do not disconnect the real machine) the view keeps the last snapshot and shows its age and the reason.
- A local window started without the flag is unchanged; existing tests pass; the gate exits 0.
- The report lists every far command used, every view field that could not be filled from the installed far docket, and what far command would fill it.
- Captures of the three remote views at 658 and 1198 wide, in the evidence folder.
- A `## Try it` block: the command, what the owner should see in each tab, where the timing readout is, and the two or three things to pay attention to when judging speed.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
