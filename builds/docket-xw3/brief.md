# Brief: docket-xw3 — Decision research: verifiable owner answers and Go marks

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-ownerid on docs/docket-xw3-owner-identity. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-xw3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-xw3/report.md, not inside this worktree. Then run `hc send t1 "[docket-xw3 report] /home/rpmessner/dev/utils/docket/builds/docket-xw3/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 82e57b6453ba78d8d690dba7492807f629500624 (origin/main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Give the owner a choice he can make about whether, and how, docket should make owner actions verifiable. Research and a written note only: no code. Read `docket show docket-xw3` (ticket file is in this worktree, uncommitted: commit it first).

## Read first
docs/specs/docket.md (who may answer, Go marks, decision 33, the owner flag); crates/docket-cli question answer and go code and docket-core records, to state exactly what is trusted today; the consumers of that trust in ~/dev/dotfiles/agents/claude-hooks (merge-approval.py) and the planned lint-configuration hook (~/dev/dotfiles/tickets/dot-v8o.md); ~/dev/AGENTS.md rules on agents and --owner.

## Threat to weigh honestly
Agents run as the same OS user as the owner, with the same files and the same shell. The realistic failure is an agent passing --owner by mistake or under a bad instruction, not a determined attacker. Say what each option does against each.

## Options to cover (add or drop with reasons)
- Keep rule-only trust, and add a Claude and pi hook that refuses any agent command containing the owner flag or writing the stores directly (where would that live; what does it miss).
- Window-only owner writes: the CLI loses the owner flag for answers and marks; only the window process writes them (what stops an agent driving or imitating the window; what the owner loses at the command line).
- A secret the agent shells cannot read (a key in the OS keyring unlocked by the desktop session, a separate OS user, a hardware key touch) signing each owner action, verified by readers.
- A human-presence check at the point of use (the hook asks through the desktop, not the terminal).
For each: what it takes, what it costs the owner per action, what still gets through, and whether it survives the same-user problem.

## Output
A note at the path `docket doc path note research owner-identity` gives (in this worktree), sources named for every factual claim, a recommendation, and a first slice. Draft the docket question for the owner in the report. Commit the note.

## Skills
research; security-audit mindset; writing-for-people; verify-before-claiming.

## Done when
The note is committed; `docket check` valid; `scripts/gate.sh` exits 0.

## Report back
The recommendation in three sentences, the note path, the drafted question, commit SHA. Then send the path.
