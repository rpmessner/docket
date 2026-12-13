# Brief: docket-dnc.6 — questions on the command line

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-questions on feat/docket-dnc.6-questions-cli. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.6 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.6/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.6 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.6/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Agents and Ryan can raise, list, answer, withdraw and wait on question records with `docket question ...`, with the question lifecycle exactly as the spec's state table and rules.

## Read first
AGENTS.md (the gate and layer rules); docs/specs/docket.md (decisions 16 to 19, the question state table and its six rules) and docs/specs/docket.design.md; the ticket; crates/ as merged, especially docket-fsm, status.rs, repository/write.rs (atomic publish: reuse it) and config.rs (main-checkout resolution from a worktree: reuse it).

## Tickets
docket-dnc.6. Read it with `foreman show docket-dnc.6` in /home/rpmessner/dev/utils/docket. Do not edit ticket files in this worktree. Report discovered work rather than creating tickets.

## Skills
- `tdd`: one test per rule under the question state table at the core's step function and at the command line; a two-process test for `wait`.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 6402d759c64930f4f790bf96d6486e0799f00a5f: Standards then Spec, plus Risk (a file format other tools will read, concurrent writers, a blocking wait). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Three builds run in parallel on this workspace: docket-dnc.6 (questions on the command line), docket-dnc.7 (window shell and Dashboard), docket-dnc.14 (this repo uses docket for its own tickets). Put each new verb in its own module and file, and keep edits to shared files (the CLI's main.rs, lib.rs, Cargo.toml) to the fewest added lines; do not reformat or reorder what is there. The coordinator merges main into your branch later.
- Lint exceptions: none. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. If you believe a protected change is needed, ask.
- Dependencies within deny.toml are allowed; no async runtime, database or network client beyond what the spec names.
- State machines are declared with the in-house docket-fsm crate (spec decision 5a); crates/docket-core/src/status.rs is the worked example. If the macro lacks something you need (it has no guards or nested states today), ask before extending it or working around it.
- New tests are Rust tests.
- You are running on a model pi has no catalogue entry for (gpt-6.3-astra). If you see context-limit or truncation trouble, hand off early at a green point and say so.
- Port the logic, leave the prototype's cruft.
- Output follows spec decision 10 (text on a terminal, JSON when piped or with --json). `question wait` prints the answer.
- `wait` watches the file without busy polling; a file-watching crate allowed by deny.toml is fine, as is a slow poll if you justify it. Idle cost matters.
- The window (docket-dnc.10) will call your question model and answer operation from the core: keep them free of terminal concerns.

## Scope and boundaries
crates/, Cargo.lock, test fixtures. Never write question or ticket files into a real repo: use fixture repos in temporary directories. Do not touch mod/ (the live Herdr view reads it; its questions.json is a different, interim thing).

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds and `scripts/gate.sh` passes.

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Include a `## Try it` block: the exact commands Ryan can run in a scratch repo to raise a question in one terminal, wait on it, and answer it from another, and what he should see. Then send the report path as specified above.
