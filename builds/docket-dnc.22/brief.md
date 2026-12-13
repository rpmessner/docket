# Brief: docket-dnc.22 — help fixes from the fresh-agent test

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-helpfix on feat/docket-dnc.22-help-fixes. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.22 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.22/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.22 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.22/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
An agent that has never seen docket can set a repo up and use every command from help and error messages alone, without a stumble that blocks.

## Read first
AGENTS.md; /home/rpmessner/dev/utils/docket/builds/docket-dnc.17/evidence/help-check-report.md (the findings; the folder is untracked, read it there); the ticket text below; crates/docket-cli/src/catalog.rs, skill.txt, tests/help.rs; docket-core check.rs and config.rs; docs/specs/docket.md (is an `init` verb in or out of the approved spec? If it is not mentioned, add it: Ryan asked for help that agents can discover, and setup from nothing is part of that; record this as a builder decision in the report).

## Ticket text (the ticket file is not on your branch yet)
1. Starting from nothing: `docket init [--prefix P]` creates tickets/ and docket.toml, refuses to overwrite, prints what it made; and the recipe appears in `--skill` and top-level help.
2. Errors name the missing prerequisite and show a valid example: missing tickets/, ambiguous or missing prefix, `questions require docket.toml` (show the `prefix = "..."` line or say `docket init`).
3. `docket ui`: help and `--skill` say an open window may be the user's; run `ui state` first; the current repo does not select a window; bound the first `events` example with `--since`.
4. `docket check`: say what it validates and show one failing example with its message. The agent renamed a report to wrong.md, moved a build folder to another ticket id and used report-r1.md, and check still said valid in an uncommitted repo. Find out why (staged-only scope?). If check only looks at staged files, add a way to check the whole tree (`docket check --all`) and say so in help; do not change what the commit hook checks.
5. `doc path --next`: show first and second report paths side by side and say the caller creates the folder and file.
6. `ready`: explain in help why an epic is never listed as ready.

## Decisions already made
- Stack on the drawer branch: your worktree starts from origin/feat/docket-dnc.9-drawer (PR #32). Another build is adding a Questions screen and editing catalog.rs `ui send` help and skill.txt on its own branch: keep your edits to those two spots minimal and additive so the later merge is simple.
- Tests first for behaviour (init, each improved error, check --all); the walking help test must cover new commands.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. No window source changes.

## Done when
Every numbered item is fixed with a test where it is behaviour; `scripts/gate.sh` passes; you re-run the eight tasks from /home/rpmessner/dev/utils/docket/builds/docket-dnc.17/evidence/help-check-brief.md yourself in a scratch folder under your worktree's target/ (with XDG_RUNTIME_DIR pointed at an empty folder for docket ui commands only, never for hc) and list any stumble that remains.

## Report back
At the standing-rules report path: what changed per item, tests, the re-run result, review findings, commit SHAs, gate tail. Then send the report path.
