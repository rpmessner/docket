# Brief: docket-dnc.37.22 — The window says when a coordinator ended, and brings it back

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-coordended on feat/docket-dnc.37.22-coordinator-ended. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.22 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.22/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.22 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.22/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 2746532cf1abb56f68b0ad63b903c278dfdcae05 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- Never start, resume or focus a real coordinator, and never run the real launcher: use a recording stand-in executable and an isolated hc.

## Goal
Two repos' coordinators were ended by a hang-up (their pane or space was closed) and the window silently showed "Coordinator: t1 (global)"; the owner found out in chat. The window must say a coordinator ended and bring it back in one action. The ticket and its note (in this worktree, uncommitted: commit it first) are the scope; the note holds the launcher contract the skills repo has settled.

## What exists
- docket-dnc.37.20 (merged in your base): coordinator link table in `crates/docket-core/src/coordinator/link.rs` (None, Global, Connected, Choose, Trouble, Offline, Starting, Focusing), the status line control, the launcher runner and its reply parsing (one line only), README "Start coordinator", spec decision 35.
- Herdr keeps finished terminals: `hc get <addr>` reports state finished, an exit code (129 or 143 for a hang-up) and reason killed; labels (role=coordinator) and cwd survive. Read `hc --skill` and probe an isolated hc for the exact fields; do not guess.

## Decisions already made
- New observation Ended { address, exit, when }: the newest finished session labelled role=coordinator at the repo's main checkout, when no live coordinator exists for the repo. It combines with the existing fallback: the status line reads "Coordinator ended" (with a relative time) and still names the global fallback where there is one. An Ended that the owner replaced (a live coordinator exists) is never shown.
- Actions in Ended: main "Resume coordinator" = launcher with `--focus REPO` (the launcher resumes a hang-up by itself); secondary "Start a new one" = launcher with `--focus --fresh REPO`. In None (never had one, or the last one exited normally) the control stays "Start coordinator" as today.
- Reply parsing for Start/Resume accepts either the existing single line, or the two-line resume reply: `<repo>: last coordinator <addr> ended by hang-up at <time>` then `<repo>: resumed <addr> at <new addr>`; the coordinator address is the NEW one. Anything else is still rejected. A launcher that rejects `--fresh` shows "this launcher cannot start fresh: update coordinator-start".
- Notice: one desktop notice per ended coordinator (keyed by its address), through the existing notification seam, not per poll, none when Herdr is offline or the owner replaced it. Text: "<repo>: coordinator ended".
- One table: extend link.rs; no second machine. Docket holds no resume logic.
- Rendered tests with real clicks and a recording launcher: Ended with fallback, Ended without, Resume with the two-line reply updating the line to the new address, Start a new one passing --fresh, old launcher rejecting --fresh, notice once. Captures at 658 and 1198 of Ended with and without fallback; ux-critique: it should read as something to act on, not as an alarm, and three controls must still fit beside Builds at 658 (if they cannot, put the secondary actions behind the main one and say what you chose).
- Another build (docket-dnc.37.21) is changing the Go tab and the owner decision type: stay out of go and backlog code.
- No lint or protected file changes. Spec decision and README.

## Skills
principles (state-machine-skeleton); tdd; ui-patterns; ux-critique; verify-before-claiming; code-review against the base: Standards, Spec, Risk (runs an executable on a click; notices).

## Done when
Every acceptance box and note item holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the extended table, what Herdr fields you used, the reply grammar, captures, tests, commit SHAs, gate tail, a Try it block. Then send the path.
