# Brief: docket-dnc.14 — the docket repo uses docket for its own tickets

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-selfhost on feat/docket-dnc.14-self-host. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.14 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.14/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.14 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.14/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
In this repo only, ticket and document work runs through `docket`: the commit hook runs `docket check`, the instructions name docket commands, a tracked docket.toml holds the prefix and document allowances, and one install step puts a release build on the path.

## Read first
AGENTS.md; docs/specs/docket.md (decision 28 and the cutover section); the ticket; the current commit hook setup in this repo (find what runs `foreman check` today and how hooks are installed); crates/docket-core/src/config.rs for what docket.toml accepts; ~/.config/foreman/foreman.toml read-only, for this repo's current document allowances.

## Tickets
docket-dnc.14. Read it with `docket show docket-dnc.14` in /home/rpmessner/dev/utils/docket. Exception to the usual rule, because this ticket is about using the tool: for the acceptance line about one real ticket's full life, ask the coordinator before creating that ticket (send the proposed title); the coordinator will tell you where to create it.

## Skills
- `tdd`: none for the configuration changes; a test that a broken ticket header makes the hook's command fail (in a fixture repo).
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 6402d759c64930f4f790bf96d6486e0799f00a5f: Standards then Spec, plus Risk (shared hook configuration). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Three builds run in parallel on this workspace: docket-dnc.6 (questions on the command line), docket-dnc.7 (window shell and Dashboard), docket-dnc.14 (this repo uses docket for its own tickets). Put each new verb in its own module and file, and keep edits to shared files (the CLI's main.rs, lib.rs, Cargo.toml) to the fewest added lines; do not reformat or reorder what is there. The coordinator merges main into your branch later.
- Lint exceptions: none. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. If you believe a protected change is needed, ask.
- Dependencies within deny.toml are allowed; no async runtime, database or network client beyond what the spec names.
- State machines are declared with the in-house docket-fsm crate (spec decision 5a); crates/docket-core/src/status.rs is the worked example. If the macro lacks something you need (it has no guards or nested states today), ask before extending it or working around it.
- New tests are Rust tests.
- You are running on a model pi has no catalogue entry for (gpt-6.3-astra). If you see context-limit or truncation trouble, hand off early at a green point and say so.
- Port the logic, leave the prototype's cruft.
- The standing rule about foreman is replaced for this build: use `docket` for ticket and document commands in this repo; use `foreman check` only to confirm other tools still accept the files.
- If the hook that runs the check lives under scripts/ or another protected path, do not edit it: send the exact proposed change to the coordinator as a question. Ryan approves protected changes.
- `stage` and `questions/` must not be introduced into tickets here while `foreman check` still has to accept them.
- The install step is a documented command or small task in this repo (for example `cargo install --path crates/docket-cli --locked`); the dotfiles install task stays with docket-dnc.11.
- docket is already installed at ~/.cargo/bin/docket from main.

## Scope and boundaries
This repo only: AGENTS.md, docket.toml, hook configuration, README or docs that name foreman commands, crates/ only if a defect blocks the ticket (say so). Do not change dotfiles, skills, ~/.config/foreman, or remove foreman. Do not touch mod/.

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds and `scripts/gate.sh` passes.

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Then send the report path as specified above.
