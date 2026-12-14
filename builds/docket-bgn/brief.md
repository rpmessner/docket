# Brief: docket-bgn — capacity lists held tickets as next to start

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-capnext on fix/docket-bgn-capacity-next. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-bgn question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-bgn/report.md, not inside this worktree. Then run `hc send t1 "[docket-bgn report] /home/rpmessner/dev/utils/docket/builds/docket-bgn/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 00fe64332411b25a14cc8be2b09d9576e4f44f6e (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- A push or merge is never yours; the guard also refuses them.

## Goal
`docket capacity` never offers a ticket that a coordinator must not start. The ticket (in this worktree, uncommitted: commit it first) is the scope, with the observed case.

## Read first
AGENTS.md; docs/specs/docket.md (capacity, build limits, pickup: unclaimed, held, waiting on you, building; decision 33a; Your steps); the capacity command and the pickup classification that `ready --go` uses in crates/docket-core; where the window shows the build limit.

## Decisions already made
- Reproduce first at the command line seam in scratch repos with separate XDG config and runtime directories. For any PTY probe set SHELL=/bin/sh and guard the config path: an earlier build's probe shell reset XDG_CONFIG_HOME and read the owner's real config.
- One rule: next is the approved, ready tickets whose pickup is unclaimed, in the existing order, cut to the free slots. Derive it from the same classification as `ready --go`; delete any second rule.
- Add to the JSON how many approved ready tickets were left out, by reason (held, waiting on owner, building), without changing existing field names. The skills launcher reads `next`: do not rename it or change its shape (a list of ids).
- A blocker in another repo (just merged, docket-sjo) already makes a ticket not ready: add one test that such a ticket is not in next.
- Tests: held, owner step, owner hold, building, unclaimed, zero free slots.
- No lint or protected file changes. Spec line for what next means; README if it documents capacity.

## Skills
diagnosing-bugs; tdd; verify-before-claiming; code-review against the base: Standards, Spec, Risk (a launcher acts on this output).

## Done when
The reproduction lists a held ticket before and not after; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): cause, the rule, JSON before and after, tests, commit SHAs, gate tail. Then send the path.
