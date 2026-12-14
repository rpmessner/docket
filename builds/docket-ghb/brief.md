# Brief: docket-ghb — Owner steps: things only the owner can do, with Done

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-steps on feat/docket-ghb-owner-steps. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-ghb question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-ghb/report.md, not inside this worktree. Then run `hc send t1 "[docket-ghb report] /home/rpmessner/dev/utils/docket/builds/docket-ghb/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: ba3764c57e4db6c0acf7042846f60e53bf49db14 (the split desk branch feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command: a hook refuses a line holding more than one commit in this repo.
- A safety hook refuses owner actions (`--owner`, direct writes to questions/ or the go and hold stores) unless the target is plainly a scratch git repository outside the owner's config. For every probe: create the scratch repo at a literal absolute path in its own command, then run later commands with `cd /literal/path && ...`, no shell variables or command substitution in paths, with XDG_CONFIG_HOME set to a literal isolated folder and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Keep fixture generators out of scripts/ (protected); use the crate's fixtures or tests folder.

## Goal
The owner has one place for things that need him but are not decisions, so coordinators stop leaving such asks in chat. His question: does docket need a surface for things that need his input but are not decisions? Read `docket show docket-ghb` (ticket file is in this worktree, uncommitted: commit it first).

## Facts
Today there are two half-versions: (1) `docket hold <id> --waits-on owner`, allowed only on approved ready tickets, shown under 'Approved, waiting on you' in the Go tab with no count (the owner complained when these were counted in the Go badge: 'has a 3 next to it but I don't see 3 things to mark go'); (2) confirm questions, which offer accept and decline for what is really 'please go and do this'. Real examples from this week: run a migration command in the main checkout; do a first backup run with a drive attached; close an app and run a cutover; create a symlink; check a theme by eye.

## This round: two slices, then stop
1. Record and command line, complete and tested. An owner step: id, repo, optional ticket (any open status) or none, instruction in plain words, 'then' (what the coordinator does once it is done), optional command or path to copy, who asked, created, state. States as a declared table with a pure step: Open -> Done | CannotDo(reason) | Withdrawn (by the asker); Done and CannotDo notify the repo's coordinator once through the existing delivery path and receipts. Verbs: create, list --json, show, withdraw (agents); done and cannot-do take the owner flag only. Decide record versus steering by the three-kinds rule in the spec and state it; my expectation is record, in git, beside questions, because it must be there tomorrow with nothing running. Existing owner holds on approved tickets become steps of the same kind: one concept; say how the old hold records are read (no migration command needed by the owner if you can read both). `docket ready --go --json` pickup for such tickets stays 'waiting_on_you'.
2. Where the list lives: rendered variants, not a final choice. Two or three, at 658 and 1198, on a fixture with eight open steps across two repos, some with tickets and some without, plus the existing Questions, Pull requests, Go and Backlog tabs populated. At least: (a) its own tab in Decisions, for example 'Your steps', with a count; (b) a section at the top of the Questions tab under its own heading, questions and steps both counted in that tab's number; (c) your best alternative. Each row: instruction, then-line, ticket if any, copy button for the command, Done, Cannot do (opens one line for the reason). No floating cards. A count is right here, since each item has an action; say how the repo button and the tab show it. Run ux-critique on each and fix what you can. Captures steps-<variant>-658.png and -1198.png, a short comparison, a recommendation, and a drafted docket choice question (do not file it). Put the variants behind a temporary environment switch.

## Decisions already made
- Go counts only tickets that can be marked; steps never add to it.
- Done is the owner's act: the owner flag, never passed by agents.
- Notifying follows the resolver, and only for configured repos (a fix for that is in progress on another branch, docket-btb; do not duplicate it, just use the existing path).
- State machine first; effects as data. No lint or protected file changes. Scratch windows only on workspace 15 silent with isolated XDG dirs, launched under the silent rule from the start; never drive the owner's window.

## Skills
principles (state-machine-skeleton); tdd for slice 1 at the core and command line seams; ui-patterns and ux-critique for slice 2; verify-before-claiming; code-review against the base: Standards, Spec, Risk (records, notices).

## Done when
Slice 1 acceptance holds with tests; the captures exist and you have looked at them; `scripts/gate.sh` exits 0 with the switch off.

## Report back
At the standing-rules report path: the record and table, verbs with examples, how old holds are read, the variants with capture paths, critique findings, comparison, drafted question, commit SHAs, gate tail. Then send the path.
