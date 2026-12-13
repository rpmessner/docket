# Brief: docket-dnc.3 — write tickets and the docket-fsm crate

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-write on feat/docket-dnc.3-write-tickets. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.3/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.3 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.3/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
`docket new`, `update`, `note`, `close`, `reopen`, `dep` and `stage` write ticket files in the canonical form foreman writes, with ticket status driven by a state machine declared with a new in-house `docket-fsm` crate.

## Read first
AGENTS.md (the gate and layer rules); docs/specs/docket.md and docs/specs/docket.design.md; the ticket; crates/ as merged (docket-dnc.2 built the ticket model, YAML reader, hand-written canonical printer, repository discovery and the read verbs: build on them, do not duplicate them). Spec decisions 5 to 9 and acceptance check 2. /home/rpmessner/dev/utils/docket/docs/specs/docket.md decision 5a (on the main checkout's branch, not yet in your worktree) and /home/rpmessner/dev/utils/docket/notes/2026-12-12-research-rust-state-machine-library.md: the state-machine decision and the compiled macro design to start from. /home/rpmessner/dev/dotfiles/builds/dot-vi4.1/report.md for exactly what each foreman write verb does to a file (run foreman's verbs only against a throwaway fixture repo to compare).

## Tickets
docket-dnc.3. Read it, including its Notes, with `foreman show docket-dnc.3` run in /home/rpmessner/dev/utils/docket (the main checkout has the latest notes). Do not edit ticket files in this worktree; the coordinator closes the ticket after verification. Report discovered work rather than creating tickets.

## Skills
- `tdd`: at the command-line seam for each verb, comparing the written file with what foreman writes for the same command in a fixture repo; core tests for docket-fsm (every declared transition, every refused pair, the table export) and for the local-date fix showing old (UTC) and new (local) behaviour.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a68cecf910afca1ca3ea192a0d9fe86ec29d78c4: Standards then Spec (the ticket), plus Risk (a file format other tools read and write, id allocation, and atomic writes). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Two other builds are running in parallel on this workspace (docket-dnc.3 write verbs, docket-dnc.4 documents and check, docket-dnc.5 graph data). To keep merges clean: put each new verb in its own module and file, and keep your edits to shared files (the CLI's main.rs dispatch, lib.rs, Cargo.toml) to the fewest added lines possible; do not reformat or reorder what is there. Expect the coordinator to merge main into your branch later.
- Lint exceptions: none. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. If you believe a protected change is needed, ask.
- Dependencies within deny.toml are allowed; no async runtime, database or network client.
- New tests are Rust tests, not Python scripts, unless a test must drive an external program in a way Rust cannot reasonably do; say why if so.
- You are running on a model pi has no catalogue entry for (gpt-6.3-astra). If you see context-limit or truncation trouble, hand off early at a green point and say so.
- `docket-fsm` is its own crate in the workspace: one `macro_rules!` macro, no dependencies, no proc-macro. It generates the state and event enums, an exhaustive match-based pure `step(state, event)` with no wildcard arm that returns the new state plus effects as data (or a refusal), and the same rules as a const table, with a function rendering the table as Mermaid stateDiagram-v2. A missing state and event pair must be a compile error; say in the report how duplicates are caught.
- If making a duplicate pair a compile error needs a new lint in the protected table, do not add it: say so and the coordinator takes it to Ryan.
- Ticket status uses it: open, in_progress, closed, with reopen; the hold status stays dropped.
- A failed write exits non-zero and leaves no partial file (write to a temporary file in the same folder, then rename).
- `stage` is an optional key: set with `docket stage <id> <name>`, cleared with `--clear`; no meaning attached.
- Id allocation for `new` follows foreman's scheme exactly, including child ids under a parent.

## Scope and boundaries
crates/ (including the new crates/docket-fsm), Cargo.toml member list and Cargo.lock, test fixtures, and AGENTS.md for a short docket-fsm usage note. Never write to another repo's tickets or documents; use fixture repos in temporary directories for anything that writes. Do not touch mod/ (the live Herdr view reads it).

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds; `scripts/gate.sh` passes; the canonical round-trip test over fixture tickets passes, and each write verb's file equals foreman's for the same command (list any difference with its reason).

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Then send the report path as specified above.
