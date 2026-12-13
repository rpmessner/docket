# Brief: docket-dnc.38 — Go marks and the build limit move to a live store in .git/docket

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-gostore on feat/docket-dnc.38-go-store. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.38 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.38/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.38 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.38/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 80ee29bc6b610e1d0e6ad27f646a52eb9787caf9 (current main plus the owner's go marks, which today are still fields in four ticket files; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Setting Go in the window no longer edits a tracked file. Go marks and the build limit live as small files under the repository's git common directory, shared by every worktree and never committed; ticket files change only through pull requests. The owner accepted this in question docket-q-8c6ff43c6c158169 (read it: `docket question show docket-q-8c6ff43c6c158169`); it corrects a design flaw in the spec. Read `docket show docket-dnc.38`.

## Read first
AGENTS.md; the ticket and the two questions (docket-q-491e24d66162114f has the options that were weighed); docs/specs/docket.md and docket.design.md wherever go marks, the build limit, `ready --go`, `capacity`, wake-ups and "tracked in git" appear; the go mark and limit code in docket-core (parse, write, owner rule, the batch operation and its Undo from docket-dnc.37.7), the CLI verbs (`go`, `ready --go`, `build-limit`, `capacity`), `docket check`, the window's reload watcher (docket-dnc.34 made it watch the git directory) and the wake-up sender; where the user-level limit currently lives.

## Decisions already made
- Three kinds of data, to be written into the spec as a numbered decision and into AGENTS.md in two lines: the record (tickets, questions, notes) is files in git; live steering (go marks, build limits) is files in `<git common dir>/docket/`; derived data (indexes, caches) may use other storage later but must be rebuildable and is never the source of truth.
- Layout: one file per mark, named by ticket id, under `<git common dir>/docket/go/`; the file holds who and when as today's value does. The repo's build limit is one file beside them. Resolve the common directory with git (`rev-parse --git-common-dir`), so a linked worktree and the main checkout read and write the same store. No database, no new dependency.
- Writes are atomic (write a temp file in the same directory, rename); clearing is a delete. The batch operation stays all or nothing: stage every file then rename, and on failure remove what was renamed; its Undo removes exactly its own marks (keep the timestamp binding).
- Owner rule unchanged: only the owner path writes marks and limits; agents never pass `--owner`. `docket check` validates the store (unknown ticket ids, malformed files) and reports stale marks on closed tickets as a warning it can clean with an explicit flag.
- An epic's mark covers its children exactly as now. A mark is cleared when its ticket closes (lazily on read is fine: a closed ticket is never go).
- Migration: reading still honours a `go:` field in a ticket file so nothing is lost mid-flight, but nothing writes it any more. A one-shot `docket go --migrate` (owner path) moves fields found in ticket files of the current checkout into the store and reports which files still carry the field for the coordinator to clean in a pull request; this branch removes the field from the four ticket files it carries after moving them into the store format in the report (do not write into the real main checkout's .git from the build: use scratch repositories for tests and say what the coordinator must run).
- The window watches the store for changes (it already watches the git directory: confirm linked worktrees and the common dir both trigger reloads) and wake-ups fire from store changes as they did from ticket edits, once per batch.
- The user-level build limit stays where it is (user config); only the per-repo limit moves.
- JSON output of `docket show`, `ready --go`, `capacity` keeps its shape (the `go` object still appears on a ticket) so skills keep working.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs. A sibling build is reworking the window's panes: keep window edits to the store wiring.

## Skills
tdd at the core store and the CLI (scratch repositories with a linked worktree, every subprocess with GIT_* scrubbed); verify-before-claiming; code-review (Standards, Spec, Risk: persistence and concurrency, two writers racing on one mark, a crash between stage and rename) against the base.

## Done when
In a scratch repository: Go set in the main checkout is visible from a linked worktree at once; `git status` stays clean in both; batch and Undo behave as before; a merge that changes a marked ticket's file loses nothing; `docket check` covers the store; the spec and README say where marks live; `scripts/gate.sh` passes; a scratch window (workspace 15 silent, scratch runtime so no coordinator is woken) shows a mark set from the CLI in another worktree without a restart.

## Report back
The layout as built, the migration steps for the coordinator on the four real repos, the spec decision text, tests, commit SHAs, gate tail, and what a second machine or a fresh clone sees (no marks: say so plainly in the README). Then send the report path.
