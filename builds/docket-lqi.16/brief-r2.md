# Brief: docket-lqi.16

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macappearance on feat/docket-lqi.16-system-appearance. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.16`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.16 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.16 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-lqi.16/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-lqi.16 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.16/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.16 report] ~/dev/utils/docket/builds/docket-lqi.16/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
On macOS the docket window follows the system light or dark appearance, including a change while it is open, and does not look for the Omarchy theme files. Requirement: `docs/specs/macos.md` M13. The code is built (commit a4b54cc); this round brings it up to the current integration branch so it can be published.


## This round
- The branch is about 334 commits behind `origin/feat/docket-dnc.37.3-split-desk`. Since your report, these landed there: the Mac test fixes (docket-lqi.22), the theme tone work (pull request 154) and the new look (pull request 182, which reworked `theme.rs` roles and added a shared look module), plus many window changes. Merge `origin/feat/docket-dnc.37.3-split-desk` into this branch (merge, do not rebase), resolve conflicts keeping both sides' intent, and rework your change where the theme code moved: the palette source still comes from the platform boundary; do not change how tones are derived or which roles use colour.
- Re-run your focused appearance tests, then the full gate once.
- Check every editor, picker, tooltip and any surface added since (the look module, Decisions pane, pull request cards, Work approvals) resolves its palette on render, so a live appearance switch cannot leave stale colours; add a test where one is missing.
- Write report-r2.md as a complete report (not a delta): what the branch contains now, review per axis against the merged base, what cannot be checked without a screen, and the one exact owner step.


## Read first
- ~/dev/utils/docket/builds/docket-lqi.16/report.md
- `AGENTS.md`; `docs/specs/macos.md` M13; your first brief `builds/docket-lqi.16/brief.md` in the main checkout `~/dev/utils/docket` (its decisions still hold except where this brief says otherwise).
- `git log --oneline HEAD..origin/feat/docket-dnc.37.3-split-desk -- crates/docket-window/src/theme.rs crates/docket-platform` before merging.


## Tickets
docket-lqi.16. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` through the platform boundary on Linux; macOS-only tests stay `cfg(target_os = "macos")`.
- Hosted Mac runs are no longer per push: the Mac workflow runs on pull requests into main or when I start it by hand. Do not ask for a push per change. If you need one hosted run before reporting, commit and send `[docket-lqi.16 push request] <what to check>` once; otherwise I run it after your report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ea9ef12f677fba1a61ea8a9ca5c19265b242c379: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Everything under "Decisions already made" in the first brief still holds, except: pull requests 154 and 158 are merged (resolve against them, do not wait), and docket-lqi.15 has not merged (still do not touch fonts or window options).
- Owner rule: builds never open or capture a window on the Mac and never contact `work_mac`; no command addressed to that machine at all. The owner drives that machine himself. The report ends with one exact step for him.
- Linux behaviour does not change.


## Scope and boundaries
- Allowed: `crates/docket-platform/` (not its boundary test), `crates/docket-window/`, `crates/docket-cli/` where the slice needs it, `docs/specs/macos.md`, `docs/platform.md`, `README.md`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This repo is public: the other machine is only ever `work_mac`; nothing about it goes in any file.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.16 devserve up`; otherwise use the launch owner docket-macappearance. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.16/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The branch contains the current `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean, `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0, and report-r2.md (complete, with Try it for the owner and Not verified) is sent as `[docket-lqi.16 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
