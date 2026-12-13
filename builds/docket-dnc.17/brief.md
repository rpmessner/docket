# Brief: docket-dnc.17 — command-line help for people and agents

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-help on feat/docket-dnc.17-help. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.17 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.17/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.17 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.17/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A person or an agent who has never seen docket can learn the whole command line from the tool itself: `docket help`, per-command help, `docket --skill`, and errors that point the way. Empty lists say so (docket-dnc.16).

## Read first
AGENTS.md; the two tickets (`docket show docket-dnc.17`, `docket show docket-dnc.16`, run in /home/rpmessner/dev/utils/docket); docs/specs/docket.md decision 10 (output contract) and the command list; crates/docket-cli/src/ as merged (main.rs argument handling, write.rs, question.rs, doc.rs, output.rs); `hc --skill` and `hc --help` as the model for agent-facing and human-facing help.

## Tickets
docket-dnc.17 and docket-dnc.16. Do not edit ticket files in this worktree. Report discovered work rather than creating tickets.

## Skills
- `tdd`: the test that walks every command and subcommand comes first and fails first; command-line tests for help exit codes and streams, unknown-command suggestions, and the empty-list messages.
- `writing-for-people` for the help text and `writing-for-agents` for `--skill`.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 3fba3df9ab04cfa0972eabbaf7a9611cb650ba88: Standards then Spec, plus Risk (you are replacing the argument parser every command depends on). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- One declaration drives parsing and help, so they cannot drift. A hand-written command table or an argument-parsing library that passes deny.toml as it stands are both acceptable: choose, and say why in the report. If the library you want fails deny.toml, do not edit deny.toml: ask.
- Existing behaviour is a contract: every command, option, output shape and exit code that works today keeps working. The existing command-line tests must pass unchanged; if one must change, say which and why.
- `doc path` keeps printing a bare path unless --json. JSON when piped stays as it is for every other command; help text and empty-list messages are for terminals, and piped output of list commands stays an empty JSON array.
- Help goes to stdout with exit 0; usage errors go to stderr with exit 2.
- Lint exceptions: none. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml.
- A branch with the window (`docket ui`, docket-dnc.7) is open as a pull request and touches main.rs lightly; include `ui` in your command table so the merge is one line. The coordinator merges main into your branch later.
- New tests are Rust tests. You are on a model pi has no catalogue entry for (gpt-6.3-astra): hand off early at a green point if you see context trouble.

## Scope and boundaries
crates/docket-cli, crates/docket-core only if help needs a fact from it, Cargo.toml and Cargo.lock, AGENTS.md and README.md where they should now point at `docket help`. Fixture repos only for anything that writes. Do not touch mod/.

## Browser checks
None.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit, at a green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on both tickets holds except the two that need a fresh agent session and Ryan (the coordinator arranges those); `scripts/gate.sh` passes.

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, the full text of `docket help` and of one command's help pasted in, review findings per axis, remaining work, commit SHA(s), final gate output. Say plainly what you could not verify. Then send the report path as specified above.
