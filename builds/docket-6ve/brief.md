# Brief: docket-6ve — docket's help says pull requests are approved on the Pull requests screen

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-mergehelp on fix/docket-6ve-merge-approval-help. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-6ve question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-6ve/report.md, not inside this worktree. Then run `hc send t1 "[docket-6ve report] /home/rpmessner/dev/utils/docket/builds/docket-6ve/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 0df3b2e548caf011916c35d275e78c68ee1f494e (origin/main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
A coordinator reading `docket --skill`, `docket question new --help` or the README learns that the owner approves a pull request on the Pull requests screen, and never files a question to get a merge. Read `docket show docket-6ve` (ticket file is in this worktree, uncommitted: commit it first). Text and help changes only; no behaviour change.

## Facts to verify in the code before writing them down
- What the Approve button records (a confirm question with the pull request URL, answered accept) and the exact notice the repo's coordinator receives (the line beginning `[docket question <id>] answered`), including what it looks like for decline.
- The command to verify before merging: `docket question show <id> --json` and which fields to check (status answered, answer accept, pull equals the pull request URL).
- That the merge-approval hook (~/dev/dotfiles/agents/claude-hooks/merge-approval.py, read only) is satisfied by that record.

## Decisions already made
- Lead the merge-approval text with the screen: open the pull request, stop; it appears on the Pull requests screen; the owner approves there; the notice arrives; verify; merge. Say plainly: do not run `docket question new --pull` for a merge.
- Remove the Merge example from `question new --help` and the skill text; replace the first help example with an ordinary choice question. If `--pull` has another legitimate use, describe that one; if it has none outside the window's own record, say it is written by the window.
- Say where try-it steps go: the pull request body.
- Write for an agent reader (writing-for-agents): imperative, exact strings, no history.
- Update any test that pins the help or skill text. No lint or protected file changes.

## Skills
writing-for-agents; verify-before-claiming; code-review against the base: Standards, Spec.

## Done when
Ticket acceptance holds; `scripts/gate.sh` exits 0; `docket check` valid.

## Report back
At the standing-rules report path: the before and after text, the facts verified and where, commit SHAs, gate tail. Then send the path.
