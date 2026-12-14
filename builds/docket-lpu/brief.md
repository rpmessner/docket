# Brief: docket-lpu — A hold survives a sync that rewrites its ticket file

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-holdkeep on fix/docket-lpu-holds-survive-sync. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-lpu question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-lpu/report.md, not inside this worktree. Then run `hc send t1 "[docket-lpu report] /home/rpmessner/dev/utils/docket/builds/docket-lpu/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: d7dc8bfcedc726cfd7ea1bed7fdbf562b6e3130d (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.

## Goal
A coordinator's hold on a ticket is never lost to a transient state seen while files change. Read `docket show docket-lpu` (ticket file is in this worktree, uncommitted: commit it first).

## Evidence
2026-12-13, skills repo: `docket hold sk-t9u.2 --waits-on sk-t9u.3` was gone, with no release, right after the main checkout fast-forwarded. Both ticket files were rewritten in place by the merge; sk-t9u.2's merged copy briefly said in_progress; sk-t9u.3 was still in progress. The window then announced sk-t9u.2 as ready.

## Read first
AGENTS.md; docs/specs/docket.md decision 33a (holds: stored under the git common dir, docket/hold/<id>; who removes them and when: expiry, source closed, approval gone); the hold store and every place that deletes or ignores a hold (command line and window); how reads happen during a git fast-forward (files replaced one by one).

## Decisions already made
- Reproduce first, at the core seam and through the command line: hold a ready approved ticket on another open ticket, then rewrite the held ticket's file through in_progress and back, and separately make it briefly missing; find which reader deletes the hold.
- The removal rule as one declared table. A hold ends only on: release by an agent; the held ticket closed; a ticket it waits on closed; an owner wait resolved (owner steps exist on another branch, docket-ghb: do not depend on it, leave a seam); the Go mark it depended on revoked by the owner. A ticket seen as in_progress, blocked, missing or unreadable does not end a hold: it is ignored for display at most.
- Cleanup of ended holds runs only from the main checkout and only when the same condition is seen on two consecutive full reads (settled), never from a partial read. Say how you tell a full read.
- A hold whose ticket is in_progress is shown as building, the hold kept underneath; when the build ends without closing the ticket, the hold applies again. State this in the spec.
- Tests: the reproduction; missing file during a read; target closes (hold ends); held ticket closes (hold ends); release; two-read settle; a linked worktree never cleans up.
- A conflicting change is waiting on another branch (docket-pbu, pending notices in the window's wake code): stay out of crates/docket-window/src/wake* unless the bug is there; if it is, tell the coordinator before editing.
- No lint or protected file changes. Spec 33a and README updated.

## Skills
diagnosing-bugs (reproduce first); principles (state-machine-skeleton); tdd; verify-before-claiming; code-review against the base: Standards, Spec, Risk (records: never lose a hold, never keep one forever).

## Done when
The reproduction loses the hold before and keeps it after; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (name later rounds report-r2.md and so on): the cause, the table, tests, commit SHAs, gate tail. Then send the path.
