# Brief: docket-dnc.1 — workspace and guardrails

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-workspace on feat/docket-dnc.1-workspace. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.1/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.1 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.1/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A Rust workspace for docket in three layers (core library, command line, window crate stub) where `docket --version` runs and the approved guardrails are in force, so every later ticket builds under them.

## Read first
The worktree's AGENTS.md; docs/specs/docket.md (decisions 1 to 5, acceptance check 10, ask-first list) and docs/specs/docket.design.md; the ticket; /home/rpmessner/dev/dotfiles/builds/dot-vi4.11/report.md (the guardrails research with the full lint configuration: this is the source for the lint table, clippy.toml, cargo-deny config, lint-floor check and gate commands); probe-gpui/ for the GPUI versions that built on this machine.

## Tickets
docket-dnc.1. Read each with `foreman show <id>`. Do not edit ticket files in this worktree; the coordinator has marked them in progress and closes them after verification. Report discovered work rather than creating tickets.

## Skills
- `tdd`: at the command-line seam for `--version`; the guardrail checks are verified by the deliberate-failure probes in the acceptance list.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 2497a79b8c310129111363498462f57bea2bbcf2: Standards then Spec (the tickets above), plus Risk (shared config: the lint table every later ticket inherits). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Rust is pinned by mise (create mise.toml with `rust = "stable"`; it exists only on the probe branch); run cargo as `command /usr/sbin/mise exec -- cargo …`.
- Lints live in one workspace-level table every crate inherits. A lint relaxed for pixel arithmetic in the window crate is a named, commented exception made now, not later.
- Ryan approves the lint configuration by reviewing the pull request the coordinator opens; commit it on this branch as its own commit so it is easy to review.
- The global commit-hook rule lives outside this repo (/home/rpmessner/.claude/hooks and the house-guard tests in the skills repo). Do not edit those: write the exact rule and test cases you propose into the report, and the coordinator applies them. Until then the hook acceptance line stays open; say so.
- Crate layout, error types and argument parser are yours within the guardrails. No async runtime in the core, no database, no network client.
- The window crate is a stub that compiles; do not build the window. Leave mod/ and probe-gpui/ untouched (the live Herdr view reads mod/).

## Scope and boundaries
New workspace files at the repo root and under new crate folders; mise.toml; .gitignore additions; a short gate section in AGENTS.md naming the gate commands. Installing cargo subcommands the gate needs (cargo-deny and the like) with `cargo install` or mise is allowed; nothing needing sudo. Keep the first full GPUI build out of the gate if it takes many minutes: say what you did.

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
`docket --version` runs from a release build; the gate commands pass on a clean checkout; a deliberate `unwrap()` on a scratch branch fails the gate (delete that branch afterwards with `git branch -D` only if it is one you created; if the hook refuses, leave it and report); the proposed hook rule and tests are in the report.

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Then send the report path as specified above.
