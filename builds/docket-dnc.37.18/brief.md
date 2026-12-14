# Brief: docket-dnc.37.18 — A step shows what it refers to and takes a result

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-steplinks on feat/docket-dnc.37.18-step-links. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.18 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.18/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.18 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.18/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 16f5d3d67d9dcce10758c1e01422ab367f1d7581 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.

## Goal
The owner can act on a step from the row itself: open the document and ticket it names, and hand back a result with Done. The ticket (in this worktree, uncommitted: commit it first) is the scope and quotes the owner's complaint.

## Read first
AGENTS.md; docs/specs/docket.md (Your steps, question evidence, the document view of the Split desk); the steps record and CLI (crates/docket-core, docket-cli) and the steps list in crates/docket-window; the question card's evidence links and how they open the document view; builds/docket-ghb/report*.md in the main checkout for the steps design.

## Decisions already made
- Reuse the question evidence component and the existing document view. No second viewer, no external opener.
- Record: add `evidence` (list of repo-relative paths or ticket ids) and `result` (optional text) to the step; old step files without them read fine. Evidence is validated on create like question evidence.
- Paths in instruction text: link them only if docket already has a path-linking rule you can reuse; otherwise explicit evidence only, and say so in the report.
- Result on Done: run ux-critique on two variants at 658 and 1198 (always-available small note affordance vs a field opened only when the step asks for a result) and choose; Done with no result must stay one click. Result is included in the coordinator notice and shown in the done list.
- Rendered tests with real clicks, in a scratch window on workspace 15 silent with a fixture repo and separate XDG dirs; never drive the owner's window.
- Captures at 658 and 1198: a step with two evidence links and a ticket, the document open beside it, Done with a result field open, the done list showing a result.
- Other builds are changing crates/docket-window/src/wake* (docket-pbu) and hold retention in docket-core (docket-lpu): stay out of both.
- The tickets skill belongs to the skills coordinator: report the wording it needs (--evidence, result), do not edit it.
- No lint or protected file changes.

## Skills
tdd; ui-patterns; ux-critique on the rendered captures; verify-before-claiming; code-review against the base: Standards, Spec, Risk (record format: old files still read).

## Done when
Every acceptance box holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): what changed, the variant chosen and why, captures list, tests, commit SHAs, gate tail, a Try it block. Then send the path.
