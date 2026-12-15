# Brief: docket-dnc.37.20 — Start or focus a repo's coordinator from the window

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-coordctl on feat/docket-dnc.37.20-coordinator-control. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.20 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.20/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.20 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.20/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: baf902653df0f8900a0ffd141d7e125c54333263 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- Never start or focus a real coordinator, and never run the real launcher or `herdr-app do` from a test or probe: use a recording stand-in executable first on PATH.

## Goal
From the window the owner can jump to a repo's coordinator in Herdr, or start one when none is running, without setting anything up. The ticket (in this worktree, uncommitted: commit it first) is the scope and quotes him.

## What exists
- docket-ds5 (merged): the status line states Connected, Choose, Trouble, None, Offline; Go → Start coordinator when `coordinator_start` is configured; the launcher contract in README "Start coordinator" (repo path as the only argument, prints `repo: started at ADDRESS` or `repo: already running at ADDRESS`, exit 0; 60 s for the command, 15 s for the labelled agent).
- The skills repo's launcher, installed as `coordinator-start` on PATH: `coordinator-start [--focus] [repo]`. Without --focus it starts or reports the running one; with --focus it also brings the terminal to the front through the Herdr app. Read /home/rpmessner/.local/bin/coordinator-start (read only) for its exact output and exit codes, including what --focus does when the coordinator already runs; do not edit it or the skills repo.
- The owner's config sets no `coordinator_start`, so today he sees no Start control at all.

## Decisions already made
- Herdr runs, docket records: docket holds no launch or focus logic. Both actions run the launcher. Focus = the launcher with `--focus` before the repo path. Document that in the launcher contract; a launcher that does not know the flag must fail visibly, not silently start a second coordinator: say how you detect that.
- Default launcher: when `coordinator_start` is unset, resolve `coordinator-start` on PATH at use time. Not found: the control says a launcher is needed and names the setting. Never a shell.
- The control lives in the status line where "Coordinator: <name>" is shown today, at every width, and is the same control in every repo. Connected: activating it focuses. None: it reads "Start coordinator" and starts. Keep Go → Start coordinator working, driven by the same code. Choose, Trouble and Offline unchanged.
- Global fallback: when the repo's notices go to the global coordinator, the status line says so ("Coordinator: <name> (global)"), activating it focuses that session, and a secondary "Start one for <repo>" starts the repo's own.
- Extend the docket-ds5 state table with Focus and Start events and a Focusing state with the same bounded wait and failure text rules as Starting. One table, no second machine.
- Failure text is specific: launcher not found, launcher exited non-zero (first line of stderr), terminal gone, Herdr offline.
- Rendered tests with real clicks and a recording launcher: focus when connected, start when none, default launcher from PATH, missing launcher, launcher failure, global fallback. Captures at 658 and 1198 of Connected, None and the global fallback.
- ux-critique the status line captures: the control must read as clickable without looking like an alarm.
- Another build (docket-idn) is adding a `requests` key to `docket ui state` and a repo status command: stay out of onboarding code.
- No lint or protected file changes. Spec decision and README.

## Skills
principles (state-machine-skeleton); tdd; ui-patterns; ux-critique; verify-before-claiming; code-review against the base: Standards, Spec, Risk (this runs an executable on a click: argument handling, no shell, bounded waits, never a second coordinator).

## Done when
Every acceptance box holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the extended table, the launcher contract, captures, tests, anything the skills launcher would need changed, commit SHAs, gate tail, a Try it block. Then send the path.
