# Brief: docket-dnc.38 — The window's own records stay out of the tracked tree

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-records on feat/docket-dnc.38-owner-records. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.38 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.38/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.38 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.38/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders, and never run any import or migration against a real repo. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.

## Goal
Setting Go, answering a question, completing an owner step or recording a hold leaves the repo's working tree untouched, and nothing the owner recorded can be lost when git replaces a file. The ticket (in this worktree; commit it first if it shows as changed) is the scope.

## The owner's decision (question docket-q-8180f93acef67b81, 2026-12-14)
Records live "outside the tracked tree, in the local data folder, joined to tickets when read". Not a records branch, not commits by the window.

## Read first
AGENTS.md; the ticket; docs/specs/docket.md (decisions on Go marks, questions, owner steps, holds, and decision 38's local sent-back records, which already live under the data folder: follow that precedent and `docket_platform::data_dir`); `crates/docket-core/src/ticket.rs` (the Decision type: only the direct grant serializes as `go` in the ticket file), `repository.rs`, `question/store.rs` (question files under the main checkout), `question/record.rs`, `pull.rs`.

## Decisions already made
- Start by listing every record the window or an owner command writes into a checkout today (Go and Backlog marks in ticket files, question files and their answers, owner steps, holds, anything else you find) and which of them an agent command also writes. Put the list in the report. Everything written by an owner action moves; say what you propose for the agent-written half of a question (the ask itself) and why. Recommendation: the whole question record moves, so one record has one home.
- One store module in docket-core owns the local records, keyed by the repo's main checkout (so every worktree of a repo sees the same Go marks and answers), under the data folder. The read path joins them onto tickets and questions in one place; callers above it must not know where a record came from.
- Old data keeps working with no step by the owner: a Go mark already in a ticket file and a question file already in a checkout are still read. Where both exist for the same thing, state one rule and test it (recommendation: the local record wins when present; an in-tree Go mark counts until the local store says otherwise). New writes go only to the local store and never touch the tree.
- An explicit command copies old in-tree records into the local store and reports what it copied, changing nothing in the tree. Removing the old in-tree copies is not part of this ticket: write it up as a follow-up for the coordinator.
- Public behaviour must not change for anyone reading through the command line: `docket show`, `ready`, `question show`, `question ls`, `step`, `check`, `ui state` and their JSON keep their shapes, including `go` and `go_from`. A merge guard in another repo finds approvals with `docket question show`; that must keep working from any worktree. If you find anything that reads the files directly instead of through a command, report it; do not change other repos.
- The store's files are plain, one record per file, written atomically, safe with two writers (the window and a command at once). A corrupt or unreadable record is reported with its path and never silently dropped or treated as "no Go".
- The spec gets the decision with the trade-offs the owner accepted, stated plainly: these records are no longer in git, so they exist on one machine and are not in history; say what backs them up or that nothing does, and how a second machine would see them (it would not: name that as a follow-up, not something to build).
- `docket check` stops flagging conditions that only existed because records were in the tree, and gains a check that a local record points at a ticket or question that exists.
- Three sibling builds are changing the window and core at the same time (a stalled-ticket derivation reading holds and questions; coordinator roles; pull requests in the decision pane; an epic map). Keep the join in one place so they merge cleanly; expect a merge.
- Protected, do not change: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.
- Spec decision (use number 42; the coordinator renumbers at integration if needed) and README.

## Ask first
Anything that deletes or rewrites an existing record; any change to a command's JSON; any change to how an approval is found.

## Skills
principles (illegal states unrepresentable; one source of truth); codebase-design for the store seam; tdd at the store and the join; verify-before-claiming; code-review against the base: Standards, Spec, Risk (persistence, owner records, anything a merge guard reads, concurrency).

## Done when
Every acceptance box holds with evidence, in a scratch repo with scratch data folders: set Go, answer, complete a step and record a hold, each followed by `git status` showing a clean tree and a fast-forward succeeding; a merged ticket file replacing an edited one loses nothing; the same records visible from a second worktree; old in-tree marks and questions still read; the copy command; two writers; a corrupt record; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the list of records and where each now lives, the precedence rule, the store layout, what the coordinator must do after merge on the real machine (exact commands, to be run by the coordinator or the owner, not by you), follow-ups, tests, commit SHAs, gate tail. Then send the path.
