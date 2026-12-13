# Brief: docket-dnc.30.7 — OS integrations behind a platform seam

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-seam on refactor/docket-dnc.30.7-platform-seam. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.7 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.7/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.7 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.7/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 0c97dcb186e2b71bd5fe3f6e6ddcb44ee9fe2e40 (local branch chore/docket-dnc.30-tickets: origin/main plus ticket files). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Ryan wants docket on macOS eventually: every OS-specific call sits behind one platform seam, Linux behaviour unchanged, and a stated inventory of what macOS needs. No macOS backend. Read `docket show docket-dnc.30.7`.

## Read first
AGENTS.md; `docket show docket-dnc.30.7` and `docket show docket-dnc.30.6` (notifications will be the first new user of the seam: leave a place for it, do not build it); docs/specs/docket.md and docket.design.md; the principles skill (deep modules, seams); every crate's use of rustix, std::os, XDG paths, process spawning, the Omarchy theme path, the control socket, screenshots.

## Decisions already made
- Inventory first (file:line, what it does, Linux-only or portable), written to docs/platform.md; then move.
- One home for it: prefer a module tree in the crate that owns the call if only one crate uses it, a small `docket-platform` crate if core and window both need it. Decide from the inventory and say why. Small interfaces named for what docket needs (watch a directory, open a path or URL, runtime/state/config dirs, theme source, control endpoint, capture), not wrappers of OS APIs.
- Calls to gh, hc and hyprctl are integrations with tools, not the OS: list them, give each one owner module, but do not force them into the platform seam.
- Enforcement: the gate must fail when OS-specific APIs are named outside the seam. guard/, scripts/ and the lint tables are protected: do NOT edit them. Propose the exact guard or lint change in the report for Ryan's approval; meanwhile add a test inside the workspace that scans sources and fails on violations.
- A new workspace crate changes Cargo.toml and Cargo.lock: allowed for that purpose only, no new external dependency.
- macOS column: for each interface, what a macOS backend needs. Try `cargo check --target aarch64-apple-darwin` only if the target is already installed; otherwise say it was not compiled. Do not install toolchains.
- Pure move: no behaviour change, no cleanup beyond the move. Another build is changing the pulls code (approval ticket choice) in parallel: keep edits there minimal and expect to merge main before close-out.

## Skills
codebase-design; verify-before-claiming; code-review (Standards, Spec, Risk) against the base.

## Done when
Inventory and docs/platform.md exist; all listed calls live behind the seam; the source-scan test fails when a violation is introduced (show it red once); `scripts/gate.sh` passes; a scratch window on workspace 15 silent still watches files, opens evidence, follows the theme and answers `ui state`; closed and verified.

## Report back
What changed, tests, commit SHAs, gate tail. Then send the report path.
