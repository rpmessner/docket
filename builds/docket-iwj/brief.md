# Brief: docket-iwj — Pull requests tab can watch a repo that has no docket tickets

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-watch on feat/docket-iwj-watch-pull-requests. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-iwj question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-iwj/report.md, not inside this worktree. Then run `hc send t1 "[docket-iwj report] /home/rpmessner/dev/utils/docket/builds/docket-iwj/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 40273283acfa1d8557e2a9e91ecf08a418afbddd (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.

## Goal
The owner can approve pull requests for repos that do not use docket tickets (his GW2 and We Go Next repos) on the same Pull requests tab. He picked this in question docket-q-512fbc46dc65747f: 'Docket learns to watch a repo for pull requests only, without tickets; add both that way'. Read `docket show docket-iwj` (ticket file is in this worktree, uncommitted: commit it first).

## Read first
AGENTS.md; docs/specs/docket.md on the Pull requests tab, merge approval records (how Approve writes a 'Merge PR?' answered question in the repo's questions folder and notifies the coordinator), decision 22c and the new NotConfigured scope rule from docket-btb (on main; merge origin/main into this branch first if it is not in your base); how the window lists pull requests (gh) and how an unreadable repo is shown; config parsing.

## Decisions already made
- Config: a new list, `watch = ['~/dev/games/gw2', ...]`, separate from `repos`. A watched repo needs only a git checkout with a GitHub remote. It has no ticket views, no Go, no Backlog, no questions, no unreadable warning, and is never initialised by docket.
- Where it shows: in the repo strip as a button like the others but visibly lighter (muted, no ticket counts), with only its pull request count; selecting it shows the Pull requests tab alone (Tickets side: one plain sentence, 'Watched for pull requests only.'). Check both widths. If that is awkward in the Split desk, propose an alternative with captures before building further.
- Approval record: docket must not write into a watched repo. Record the approval in docket's own state under the XDG state or data folder (decide by the three-kinds rule: it is a record the owner may want to audit, so durable, outside git; state it in the spec), same fields as a pull approval today, and show already-approved pull requests as approved after a restart.
- How a coordinator learns of the approval and verifies it: the notice goes to a coordinator found by the same resolver, treating a watched repo as in scope for pull request notices only; and a command lets a coordinator verify, read-only: `docket pull show <url> --json` giving approved true or false, when, and by the owner's window. A coordinator merges only on that. Never a question.
- Scope rule: watched repos count as configured for pull request notices only, nothing else. Say exactly how this composes with NotConfigured.
- State machine: reuse the existing pull request lifecycle table; no new one unless it differs.
- Tests: config parsing; a watched repo with no tickets folder renders without warnings; approve writes the external record and sends one notice; restart shows approved; `docket pull show`; nothing is written inside the watched repo (assert the tree is unchanged); a repo in both lists is treated as a normal repo.
- gh is stubbed in tests as elsewhere. Scratch windows only on workspace 15 silent with isolated XDG dirs, launched under the silent rule; never drive the owner's window. No lint or protected file changes.

## Skills
principles; tdd; ui-patterns; ux-critique on the renders; verify-before-claiming; code-review against the base: Standards, Spec, Risk (never write into a watched repo; approvals must be verifiable).

## Done when
Acceptance holds; captures watch-*.png at 658 and 1198 of a watched repo selected with one open and one approved pull request, and of the strip with two normal and two watched repos; README and spec updated, including the exact config lines for the owner; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, the record location and shape, the verify command, Try it with the config lines, captures, commit SHAs, gate tail. Then send the path.
