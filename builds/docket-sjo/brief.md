# Brief: docket-sjo — A ticket can be blocked by a ticket in another repo

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-crossdep on feat/docket-sjo-cross-repo-blockers. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-sjo question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-sjo/report.md, not inside this worktree. Then run `hc send t1 "[docket-sjo report] /home/rpmessner/dev/utils/docket/builds/docket-sjo/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 16f5d3d67d9dcce10758c1e01422ab367f1d7581 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.

## Goal
The owner can plan across repos: `docket dep add` accepts a blocker that lives in another configured repo, and readiness, checks, notices and the window all respect it. The ticket (in this worktree, uncommitted: commit it first) is the scope.

## Read first
AGENTS.md; docs/specs/docket.md (dependencies, readiness, the graph, config repos, decision 33a on holds, which already resolve a ticket in another configured repo: reuse that resolution, do not write a second one); crates/docket-core graph and repository code; how `check` validates deps; how the window reads several repos.

## Decisions already made
- Reproduce today's behaviour first and record it.
- Design before code, in the report's first section, as a short decision list: how a foreign blocker is written in the ticket file (prefer the bare id if prefixes are unique across configured repos, with a clear error when two configured repos share a prefix; otherwise a qualified form; whichever you choose must survive being read on a machine where that repo is not configured), and where resolution happens.
- The rule as one table (blocker state x reachable): closed and readable -> not blocking; open -> blocking; repo not configured, unreadable, or id missing -> blocking, and check reports which. Never treat unknown as closed.
- A dependency is a plan record: it is stored in the waiting ticket's file only. Nothing is written into the other repo.
- Cycles across repos are detected by check from any repo in the cycle that can read the others.
- Ready notices for a ticket unblocked by a foreign close go through the existing notice path; another build (docket-pbu, pull request open) changes crates/docket-window/src/wake*: do not edit those files; if a foreign close needs a new trigger, describe it and tell the coordinator.
- Another build (docket-lpu, pull request open) changes hold retention in docket-core pickup: stay out of it.
- Window: the blocker shows with its repo name wherever blockers show, and opens in the document view. Rendered test with a real click; captures at 658 and 1198 from a scratch window on workspace 15 silent with fixture repos and separate XDG dirs.
- CLI: dep add, dep rm, show, tree, ready, check, all with --json carrying the repo of a foreign blocker.
- No lint or protected file changes. Spec decision and README.
- The tickets skill belongs to the skills coordinator: report the wording, do not edit.

## Skills
tdd at the core seam and the command line; principles (state-machine-skeleton for the rule table); verify-before-claiming; code-review against the base: Standards, Spec, Risk (record format read by older docket builds and on machines with different config: say what an older build does with the new form).

## Done when
Every acceptance box holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the design decisions, the table, tests, captures, commit SHAs, gate tail, a Try it block with two scratch repos. Then send the path.
