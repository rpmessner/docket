# Brief: docket-dnc.41 — check must not fail in a worktree over a mark for a ticket the branch does not have

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-gounk on fix/docket-dnc.41-go-unknown-worktree. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.41 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.41/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.41 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.41/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: d7460b4c3ec21e4ef2b7882fca534c89f5ad0e38 (current main plus this ticket; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
A build in a worktree can run `docket check` and commit when the owner has set Go on a ticket filed after the worktree's base. Read `docket show docket-dnc.41`. Small and urgent: builds in other repos are blocked at commit today.

## Reproduce first
Scratch repository (every git subprocess with GIT_* scrubbed): commit a ticket, add a linked worktree, then in the main checkout file a second ticket and mark it Go with the owner path. `docket check` in the worktree fails with "unknown go ticket in this checkout". Keep as the failing test at the CLI.

## Decisions already made
- Whether a checkout is the main one or a linked worktree comes from git (git dir equals common dir), behind the existing helper if one exists.
- A mark whose ticket file is absent from the current checkout is never an error. Main checkout: one warning line naming the id. Linked worktree: nothing. The same for every reader (ready --go, capacity, the window): skip it quietly in that checkout.
- `check --clean-go --owner` removes unknown-ticket marks only in the main checkout; in a linked worktree it refuses with a sentence saying to run it there. Stale marks on closed tickets keep their current handling.
- Malformed mark files are still errors everywhere.
- Update decision 33's text and the README sentence on check. Do not touch the window's panes.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
The reproduction passes; acceptance in the ticket; `scripts/gate.sh` passes. No window needed.

## Report back
Cause, change, tests, commit SHAs, gate tail. Then send the report path.
