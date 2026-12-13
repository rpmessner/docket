# Brief: docket-dnc.19 — keep builds fast as the dependency tree grows

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-speed on feat/docket-dnc.19-build-speed. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.19 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.19/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.19 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.19/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Measured, lasting headroom on build times: command-line work never compiles or links GPUI, a new build worktree reuses compiled dependencies, and links are fast. Numbers before and after.

## Read first
AGENTS.md; `docket show docket-dnc.19` run in /home/rpmessner/dev/utils/docket; `docket help`; the workspace Cargo.toml, crates/*/Cargo.toml, scripts/gate.sh (read only), README.md install section.

## Tickets
docket-dnc.19. Do not edit ticket files in this worktree. Report discovered work rather than creating tickets.

## Skills
- `tdd`: none for build configuration; a test or scripted check that building the CLI without the window feature compiles no gpui crate (for example from `cargo tree` or build output).
- `verify-before-claiming` before writing the report: every number comes from a command you ran, with the command shown.
- `code-review` on your diff against 65f276725a35957df04ccc8acb851b99c29a9da2: Standards then Spec, plus Risk (shared build configuration, the install path, the gate). Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Order of work: (1) measure and write the baseline numbers into the report file straight away; (2) the feature flag or separate binary that keeps GPUI out of CLI builds; (3) sccache; (4) linker and debug-info settings; (5) measure again.
- sccache and mold are NOT installed (Ryan installs them with his password; he has been given the command). Check with `which sccache mold`. Do steps 1 and 2 regardless. For 3 and 4, if a tool is missing, prepare the configuration so that it is used when present and skipped when absent, show that the build still works without it, and say in the report which measurements you could not take. Never try to install system packages.
- Protected and near-protected files: do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. Profile, linker and rustc-wrapper settings (workspace Cargo.toml [profile.*], .cargo/config.toml) are near-protected: send the exact proposed lines and what each does to the coordinator as one question before committing them. If the gate script itself would need a change for the feature flag, send that as a question too.
- The installed `docket` must still offer `docket ui`: the default install includes the window; a documented flag builds without it. The gate must keep covering the window crate.
- A machine-specific path or setting must not be committed: per-user settings go in documentation, not in tracked config, unless they are safe on any machine.
- Cranelift is held in reserve: do not adopt it.
- A window build (docket-dnc.8, Graph) is open as a pull request and touches only crates/docket-window; do not edit that crate's sources.
- You are on a model pi has no catalogue entry for (gpt-6.3-astra): hand off early at a green point if you see context trouble.

## Scope and boundaries
Cargo.toml files, crates/docket-cli (only what the feature flag needs), README.md and AGENTS.md build notes, a small script under a non-protected path if measuring needs one. Do not touch mod/.

## Browser checks
None.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds or is blocked on a missing tool. A partial report must say partial and list exactly what remains.

## Done when
Every acceptance box on the ticket holds, or is marked blocked on a tool Ryan has not installed; `scripts/gate.sh` passes; `docket ui` from a default install still opens (launch it, confirm the window maps with `hyprctl clients`, close what you opened; no input, no screen capture).

## Report back
At the standing-rules report path: the before and after table, each command used, what changed, review findings, what is blocked and on what, commit SHA(s), final gate output. Then send the report path as specified above.
