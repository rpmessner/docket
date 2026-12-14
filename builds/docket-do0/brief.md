# Brief: docket-do0 — check --all reports files in declared legacy folders as errors

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-legacy on fix/docket-do0-legacy-folders. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-do0 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-do0/report.md, not inside this worktree. Then run `hc send t1 "[docket-do0 report] /home/rpmessner/dev/utils/docket/builds/docket-do0/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 5aa1ac3c8ddcdd617575dfb928bc3506a788f770 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder. Never read the owner's real config or reach the real hc. For any PTY probe set SHELL=/bin/sh: a default shell resets XDG_CONFIG_HOME.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.

## Goal
`docket check --all` passes on a repo whose only out-of-place Markdown sits in folders its docket.toml declares as legacy. The ticket (in this worktree, uncommitted: commit it first) is the scope.

## Evidence
The we_go_next_dev coordinator, 2026-12-13: with `[docs] legacy = [...]` naming four folders, `check --all` "reports only the four legacy folders", so valid is false on every onboarded repo. I have not reproduced it: do that first, and say exactly what is reported (errors or warnings, per file or per folder) before deciding what is wrong. If today's output is intended by the spec, stop and tell me what the spec says.

## Read first
AGENTS.md; docs/specs/docket.md on document placement, `[docs] allow` and `legacy`, and what `check --all` adds over `check`; the check command and its document rules.

## Decisions already made
- Legacy means: existing files there may stay and be edited; new files belong where `docket doc path` says. So a file under a declared legacy folder is not an error. Report a count of legacy files as information, not as a failure; valid stays true.
- A file outside both allow and legacy is still an error.
- If check can tell a legacy file is new (untracked or added in the working tree), that may be a warning; decide and state the rule.
- Another build (docket-ir2) is working on init and onboarding in the same crate: stay within check's document rules.
- No lint or protected file changes. Spec line for legacy; tests at the command line seam.

## Skills
diagnosing-bugs; tdd; verify-before-claiming; code-review against the base: Standards, Spec, Risk.

## Done when
The reproduction is invalid before and valid after; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): what was reported before, the rule, tests, commit SHAs, gate tail. Then send the path.
