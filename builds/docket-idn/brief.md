# Brief: docket-idn — repo request says what happens next and can report its status

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-repostatus on feat/docket-idn-repo-status. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-idn question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-idn/report.md, not inside this worktree. Then run `hc send t1 "[docket-idn report] /home/rpmessner/dev/utils/docket/builds/docket-idn/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: a3e2d8af25a001f46db454d188ec558191f7f784 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window, and never read or write his real config or data folders: a real request from another repo is pending there right now. Use scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.

## Goal
After `docket repo request`, the asking coordinator knows what the owner will see and can check where the request stands, and another coordinator can confirm from `docket ui state` that the window has it. The ticket (in this worktree, uncommitted: commit it first) is the scope.

## Read first
AGENTS.md; docs/specs/docket.md on repo requests (docket-ir2, just merged: states Requested, Added, Declined, Withdrawn; the record in the owner's data area; the Review entry in the repo row); the request command and the onboarding module; what `docket ui state` reports and how it is built.

## Decisions already made
- `repo request` prints "Requested", then one line: what the owner sees (Review <name> in the docket window's repo row) and that `docket repo status` shows where it stands. Same extra line in --json as a field, not as prose on stdout.
- `docket repo status [--json]` in a checkout: one of none, Requested, Added, Declined, Withdrawn. Added means the checkout is in the owner's config, whatever the record says (config wins). Reading only: it never changes the record.
- Declined is visible to the asker: say it plainly, and that the owner can still add the repo by hand.
- `docket ui state` gains a `requests` list: path, prefix, tickets, requester, state, for pending requests only. Do not rename or remove existing keys.
- No change to who may add. No lint or protected file changes.
- `--skill` onboarding section and the spec updated; README if it lists the repo commands.
- Another build (docket-dnc.37.19) is changing the Decisions tab row: stay out of the view code for tabs.

## Skills
tdd at the command line seam and the ui state seam; verify-before-claiming; code-review against the base: Standards, Spec, Risk (status must not leak anything the asker could not already read, and must never write).

## Done when
Every acceptance box holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): outputs before and after, tests, commit SHAs, gate tail. Then send the path.
