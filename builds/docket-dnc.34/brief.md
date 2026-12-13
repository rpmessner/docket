# Brief: docket-dnc.34 — An unreadable repo is shown as unreadable; a failed write says why

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-unread on fix/docket-dnc.34-unreadable-repo. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.34 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.34/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.34 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.34/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 7033ac4a6c1d5a34d3387db455daaab3896be0cb (current main plus two ticket files). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
When docket cannot read or write one of the configured repos, the owner sees that on the repo itself and on the control that failed, in plain words, and it clears by itself when the repo is healthy again. Read `docket show docket-dnc.34`: what happened and the acceptance list are the contract. Use the word owner in product text, never a person's name (a workspace test enforces it).

## Read first
AGENTS.md; `docket show docket-dnc.34`; how the window loads each repo (model, snapshots, reload) and what it does today when the store or git fails; the pulls approve path and its receipt (open pull request 59, branch origin/feat/docket-dnc.33-pull-approval, changes that path to one click with no ticket: build on main as given, keep your edits to the failure branch small, expect a merge); how the CLI reports 'not inside a git checkout'; ui-patterns for error copy (say what happened, why, what to do).

## Decisions already made
- Reproduce first in a scratch window: a scratch repo with `git config core.bare true` set while the window is open, and separately one whose directory is moved away. Capture what the owner sees today.
- A repo has an explicit health state in the model (readable, unreadable with a reason and since-when), set by the normal reload; as a small table if it gains more than two states. No new polling.
- Unreadable: the repo button carries a distinct marker (not the question or pull request badge colours); each screen for that repo shows one message instead of stale rows: what is wrong in the owner's words (for example "form-engine is not a usable git checkout: git reports it as bare"), since when, and the command line that shows detail (`docket check`). Never offer to fix the repo.
- A failed write (approve, answer, go, build limit) shows the cause on the control that failed, using the store's error translated to plain words, and leaves the control ready to retry.
- Recovery: when the reload succeeds again the marker and message go without a restart.
- One desktop notification when a repo becomes unreadable while the window is open, through the existing notification policy and key; none at recovery.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
diagnosing-bugs (reproduce first); tdd; ui-patterns for the copy; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Acceptance in the ticket; tests cover becoming unreadable, the message, a failed write's text, recovery, the single notification; `scripts/gate.sh` passes; scratch windows on workspace 15 silent, closed and verified. Never touch a real repo's git config.

## Report back
Cause of the silent failure, what changed, the copy used, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.34/evidence/ in the main checkout (before/after of the repo button, a screen, the failed Approve), stub data only. Then send the report path.
