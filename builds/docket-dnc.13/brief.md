# Brief: docket-dnc.13 — Formal check of the merge approval rule

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-formal on test/docket-dnc.13-formal-merge-rule. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.13 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to ~/dev/utils/docket/builds/docket-dnc.13/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.13 report] ~/dev/utils/docket/builds/docket-dnc.13/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: a1878ac1a19adaeef46f70848f194c5290925d7f (current main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
State and check, against the built code, the property the design pack marks "Formal check: recommended": a merge is allowed only when an answered confirm question that accepted it names that pull request. The owner set this ticket to go; that is his start of the `create-formal-verification-skill` work the ticket names. Read `docket show docket-dnc.13`.

## Read first
AGENTS.md; the ticket; ~/.claude/skills/create-formal-verification-skill/SKILL.md and follow it (it leaves a repo-local verify skill; also read maintain-formal-verification-skill and statechart for what they expect); docs/specs/docket.md decision 21 and the question machine in docs/specs/docket.design.md; the built question machine (docket-fsm table, the question lifecycle in docket-core including reopen, withdraw, pull questions without a ticket, `approves`); the two enforcers outside this repo, read only: ~/dev/dotfiles/agents/claude-hooks/merge-approval.py and ~/dev/utils/skills/pi/house-guard (its merge rule and test.ts).

## The property, to sharpen and then check
1. Machine: in every reachable state of a question, `approves(url)` is true only if kind is confirm, status is answered, the answer is accept and url is in its evidence or is its pull. No sequence of events (answer, decline, choose, write, reopen, withdraw, re-answer, edits the CLI allows) reaches an approving state any other way; reopening or withdrawing an accepted question stops it approving.
2. Authority: only the owner path can produce an accepting answer (what the code actually enforces, and what it does not: say plainly where this rests on convention, such as agents not passing --owner).
3. Enforcers agree with the core: for the same question files, the Python hook and the pi guard allow exactly when the core's `approves` does. Find every difference by running all three over generated question files (each kind, status, answer, evidence shape, pull field, malformed input), not by reading alone.
4. Command parsing: forms of `gh pr merge` the enforcers allow always identify exactly one pull request whose approval was checked.

## Decisions already made
- Check the built artefacts, not a hand model alone: if the skill has you write a model, tie it to the code (generated from the machine's table, or an exhaustive test over the real `step`) so it cannot drift silently.
- You may add tests and the repo-local verify skill in this repo. You may not change the hook or the guard (other repos) or protected files here: report differences as findings with a failing case each.
- Any counterexample or disagreement: do not fix in this build unless it is a one-line defect in docket-core with an obvious test; list each with a reproducer so the coordinator files tickets.
- Toolchain: use what is installed; if the skill needs a tool that is missing, ask the coordinator (question message) and continue with what can be checked meanwhile.
- No private repo content in this public repo: describe the hook's behaviour, do not paste its file.

## Skills
create-formal-verification-skill (the method); tdd for any regression test; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
The property is written down; the check runs from one command and is wired where the skill says; the three-way agreement run exists and its result is reported; every counterexample has a reproducer; `scripts/gate.sh` passes.

## Report back
The property as checked, what is proven versus tested versus assumed, each finding with severity and reproducer, how to re-run, commit SHAs, gate tail. Then send the report path.
