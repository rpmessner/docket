# Brief: docket-btb — The global coordinator is told only about configured repos

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-scope on fix/docket-btb-coordinator-scope. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-btb question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-btb/report.md, not inside this worktree. Then run `hc send t1 "[docket-btb report] /home/rpmessner/dev/utils/docket/builds/docket-btb/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: bd3f80f2b2c76a95c2d6cd44fd67234c6b3fa3b5 (origin/main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command: a hook refuses a line holding more than one commit in this repo.
- Every probe you run must use an isolated XDG_CONFIG_HOME and a recording hc stand-in first on PATH. Never let a command of yours read the owner's real config or reach the real hc: that is the very bug.

## Goal
A docket command or window acting on a repository that is not in the owner's config never delivers a notice to anyone. Read `docket show docket-btb` (ticket file is in this worktree, uncommitted: commit it first).

## Evidence
2026-12-13: `docket question answer <id> accept --owner` run in a throwaway repo under /tmp, with the owner's real config (four repos listed, `coordinator = "t1"` as the global default) and the real hc on PATH, delivered '[docket question map-q-…] answered' to terminal t1. Reproduce exactly this with an isolated config of the same shape and a recording hc before changing anything.

## Read first
AGENTS.md; docs/specs/docket.md decisions 22b and 22c; crates/docket-core/src/coordinator.rs (resolution order: label, agent, repo, global, ambiguous, unreachable) and every caller that delivers (answers, Go wake-ups, pull request notices, triage notices; command line and window); how config repos are matched to a checkout (main checkout and linked worktrees through the git common dir).

## Decisions already made
- A repo is in scope when its git common dir equals that of a repo listed in config (so linked worktrees of a configured repo are in scope). Compare canonical paths.
- Out of scope: resolution returns a distinct NotConfigured outcome; nothing is sent by any path; the command line prints one line ('not a configured repo: no notice sent') on stderr and still exits 0 for the action itself; the window never shows such a repo anyway.
- The global address and the per-repo config address apply only to in-scope repos. Label and sole-session resolution also apply only to in-scope repos: no opt-in for unconfigured repos in this ticket.
- No config at all (fresh machine, tests): same as out of scope, nothing sent.
- Declare the outcome in the resolver's existing table; do not add flags at call sites. One place decides scope.
- Tests at the core seam and the command line: scratch repo outside config sends nothing for each notice kind; configured main checkout and its linked worktree still deliver; path given with ~ or a symlink still matches.
- Spec 22c and README updated. No lint or protected file changes.

## Skills
diagnosing-bugs (reproduce first); tdd; verify-before-claiming; code-review against the base: Standards, Spec, Risk (do not stop delivery for real repos).

## Done when
The reproduction sends before and nothing after; real-shaped configured repos still deliver in tests; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: reproduction before and after, what changed, tests, commit SHAs, gate tail. Then send the path.
