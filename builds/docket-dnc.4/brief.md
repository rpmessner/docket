# Brief: docket-dnc.4 — documents and check: doc path, check, docket.toml

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-check on feat/docket-dnc.4-documents-check. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.4 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.4/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.4 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.4/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
`docket doc path` hands out the same document paths foreman does, `docket check` validates tickets and the document layout, and a repo can carry a tracked `docket.toml` with its prefix and document allowances.

## Read first
AGENTS.md (the gate and layer rules); docs/specs/docket.md and docs/specs/docket.design.md; the ticket; crates/ as merged (docket-dnc.2 built the ticket model, YAML reader, hand-written canonical printer, repository discovery and the read verbs: build on them, do not duplicate them). Spec decisions 9, 13 to 15 and acceptance checks 3 and 5. /home/rpmessner/dev/dotfiles/builds/dot-vi4.1/report.md and /home/rpmessner/dev/dotfiles/builds/dot-7zo.3/report.md for foreman's check and doc path behaviour; `foreman doc path` and `foreman check` (read-only, run in existing repos) are the reference. foreman.toml in a repo holds the allowances today.

## Tickets
docket-dnc.4. Read it, including its Notes, with `foreman show docket-dnc.4` run in /home/rpmessner/dev/utils/docket (the main checkout has the latest notes). Do not edit ticket files in this worktree; the coordinator closes the ticket after verification. Report discovered work rather than creating tickets.

## Skills
- `tdd`: at the command-line seam: `doc path` for every kind against foreman's answer, from a main checkout and from a worktree; `check` accepting and refusing fixture repos.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a68cecf910afca1ca3ea192a0d9fe86ec29d78c4: Standards then Spec (the ticket), plus Risk (worktree path resolution and a check that gates commits). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Two other builds are running in parallel on this workspace (docket-dnc.3 write verbs, docket-dnc.4 documents and check, docket-dnc.5 graph data). To keep merges clean: put each new verb in its own module and file, and keep your edits to shared files (the CLI's main.rs dispatch, lib.rs, Cargo.toml) to the fewest added lines possible; do not reformat or reorder what is there. Expect the coordinator to merge main into your branch later.
- Lint exceptions: none. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. If you believe a protected change is needed, ask.
- Dependencies within deny.toml are allowed; no async runtime, database or network client.
- New tests are Rust tests, not Python scripts, unless a test must drive an external program in a way Rust cannot reasonably do; say why if so.
- You are running on a model pi has no catalogue entry for (gpt-6.3-astra). If you see context-limit or truncation trouble, hand off early at a green point and say so.
- `doc path` resolves to the main checkout even when run from a worktree (git common dir), as foreman does. The questions/ folder is part of the layout but question commands are a later ticket.
- `check` refuses a newly added Markdown or HTML document outside the layout and names the `docket doc path` command for it; same exemptions as foreman.
- For a repo with no docket.toml, read foreman's config read-only for the prefix and allowances; never write it.
- `check` warns (does not fail) when a `stage` key or a questions/ folder appears in a repo whose hooks still call foreman.
- Comparing `docket check` with `foreman check` across this machine's repos is an explicit test outside the gate, like the existing differential.

## Scope and boundaries
crates/, Cargo.lock, test fixtures. Never write to another repo's tickets or documents; use fixture repos in temporary directories for anything that writes. Do not touch mod/ (the live Herdr view reads it).

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds; `scripts/gate.sh` passes; `docket check` agrees with `foreman check` on the repos registered on this machine (report the command and result), and runs in under 100 ms on the largest (report the timing).

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Then send the report path as specified above.
