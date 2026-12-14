# Brief: docket-r1l

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-launcher on feat/docket-r1l-launcher-entry. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-r1l --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-r1l question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-r1l/report.md, not inside this worktree. Then run `hc send t1fx "[docket-r1l report] /home/rpmessner/dev/utils/docket/builds/docket-r1l/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
On Linux, docket appears in the desktop's app launcher (Omarchy's app menu) and the owner can open or reopen its window from there, without a terminal. Today the only way is `docket ui` in a shell; when the window was closed on 2026-12-14 he could not get it back.


## Read first
- `AGENTS.md` and `tickets/docket-r1l.md` in this worktree.
- `README.md`: the install section (`cargo install --path crates/docket-cli --locked`) and anything about opening the window.
- `crates/docket-platform/src/` (`desktop.rs`, `control.rs`, `lib.rs`): OS-specific code lives only in this crate; `crates/docket-platform/tests/boundary.rs` enforces it and is protected.
- How `docket ui state` and `docket ui send` find a running window (the control socket), in `crates/docket-window/src/control.rs` and the CLI's `ui` command: a second launch should use this to find the open window.
- Existing entries in `~/.local/share/applications/` on this machine for the local convention (read names only; do not change them).
- The `omarchy` skill for how the launcher finds applications.


## Tickets
docket-r1l. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at two seams: the text of the desktop entry (a pure function: name, Exec with an absolute binary path, working folder, icon, categories) and "a second launch with a window open": the decision is a pure function of whether a window answers, tested with a fake.
- `principles`; `ui-patterns` is not needed (no new screen).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1904e49e6443b505d673bfee2fac018b889a998f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The entry is installed by docket itself, with an explicit command (for example `docket ui install-launcher`, name yours to fit `docket help`), not by cargo and not by the dotfiles repo: docket must work on a machine without the owner's dotfiles. It writes to the user's applications folder under the XDG data home and is safe to run twice. Add the matching remove command only if it is trivial.
- The entry starts the window from the home folder with the installed binary's absolute path.
- A launch while a window is already open must not leave two windows: it brings the open one forward if the platform allows, otherwise it exits saying one is open. State which you achieved on Hyprland and why.
- macOS is out of scope (docket-lqi is parked): the command says so there and exits cleanly.
- An icon: use one that already exists in the repo if there is one; otherwise a themed generic icon name. Do not draw a new one.
- The build never writes to the owner's real applications folder or config. The owner (or the coordinator at close-out) runs the install command.


## Scope and boundaries
- Allowed: `crates/` and `README.md`. OS-specific calls stay in `docket-platform`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. If the boundary test's name list would need a new API name, stop and ask: that is the owner's approval. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- Tests use scratch XDG folders at literal paths and never the real user config, data folder or live Herdr. Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window.
- Sibling builds running now: docket-farview (an example under `crates/docket-window/examples`), docket-busytest (test helpers, docs), docket-macsetup (a script), docket-editwarn (`docket check`). Expect small merges in the CLI's command table and README.
- The ticket file in this worktree is already the right version. Do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-r1l devserve up`; otherwise use the launch owner docket-launcher. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-r1l/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Running the install command against a scratch XDG data home writes a valid desktop entry (`desktop-file-validate` if installed; otherwise show the file) and a second run changes nothing.
- A test shows the second-launch rule; a scratch-window check on workspace 15 shows what actually happens on Hyprland when the entry's command runs twice.
- `docket help` lists the command; README says how to install the launcher entry and how to open the window.
- `RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block: the one command the owner runs, where docket then appears in the app menu, and what he should see when he launches it with a window already open.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
