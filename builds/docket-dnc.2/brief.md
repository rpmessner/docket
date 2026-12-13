# Brief: docket-dnc.2 — read tickets: show, ls, ready, tree

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-read on feat/docket-dnc.2-read-tickets. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.2/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.2 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.2/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
`docket show`, `ls`, `ready` and `tree` read the existing ticket files and agree with foreman's output on every existing ticket, apart from the listed quirk fixes, in under 30 ms.

## Read first
AGENTS.md (the gate and layer rules); docs/specs/docket.md decisions 1 to 3, 5 to 7, 10, 13, acceptance checks 1 to 3, the verification plan and the ask-first list; docs/specs/docket.design.md (records and the ticket status chart); the ticket; /home/rpmessner/dev/dotfiles/builds/dot-vi4.1/report.md (the ticket format contract and quirks, with examples). `foreman show <id> --json`, `foreman ls --json`, `foreman ready --json`, `foreman tree <id> --json` are the reference behaviour: run them, read-only.

## Tickets
docket-dnc.2. Read it with `foreman show docket-dnc.2`. Do not edit ticket files in this worktree; the coordinator has marked it in progress and closes it after verification. Report discovered work rather than creating tickets.

## Skills
- `tdd`: at the command-line seam (the binary as a subprocess) for the verbs and the differential test; property tests in the core for parse/write/parse stability. Red first for each quirk fix, showing old and new behaviour.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 0d7fdbabf4add023761ccc58cd404f1cfc4e211b: Standards then Spec (the ticket), plus Risk (a file format other tools write, and the core model every later ticket uses). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Ticket repos on this machine with a tickets/ folder, for the differential test: find them under /home/rpmessner/dev (main checkouts only, not worktrees; `foreman` knows them via its config, readable read-only). The spec says seven repos and 943 tickets at the time of writing; report the real numbers.
- The differential test must not be part of the default gate if it depends on this machine's repos or on foreman being installed: make it an explicitly invoked test (ignored by default or behind an env var), and say how to run it. The gate must stay hermetic with fixture tickets.
- Quirk fixes: natural id sort, local dates, `ready` omits a ticket whose parent is closed, the hold status dropped. Everything else matches foreman.
- Output: JSON when piped, readable text on a terminal, `--json` forces JSON. Text format is yours.
- Repo discovery: the current directory's repo; prefix inferred from existing tickets when there is no docket.toml (docket.toml itself is a later ticket). The user config file listing repos and `--all` may be minimal here if nothing in this ticket needs them: say what you left.
- Lint exceptions: none expected. If you believe one is needed, ask; do not touch the lint table, guard/ or scripts/.
- Dependencies: adding crates (argument parser, serde, a YAML/frontmatter parser) is allowed within deny.toml; no async runtime, database or network client.

## Scope and boundaries
crates/ and Cargo.lock, test fixtures, and AGENTS.md if a command needs documenting. Read-only against every ticket repo: never write to another repo's tickets. Do not touch mod/ (the live Herdr view reads it), guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml or the lint tables.

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds; `scripts/gate.sh` passes; the differential run's command, counts and result are in the report, with every difference either fixed or listed as one of the approved quirk fixes; timing for a read command over the largest repo from a release build is reported (hyperfine if installed, else a loop) beside foreman's time for the same command.

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Then send the report path as specified above.
