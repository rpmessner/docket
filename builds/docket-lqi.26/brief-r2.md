# Brief: docket-lqi.26

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-icon on feat/docket-lqi.26-app-icon. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.26`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.26 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.26 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-lqi.26/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-lqi.26 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.26/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.26 report] ~/dev/utils/docket/builds/docket-lqi.26/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-lqi.26 with the owner's pick, Ticket D: Docket.app on macOS and the Linux desktop entry show the Ticket D icon, generated from the committed render script.


## Read first
- `AGENTS.md`, `docs/specs/macos.md`; `docket show docket-lqi.26` in the main checkout `~/dev/utils/docket`.
- The design round commit a660a81f (`builds/docket-lqi.26/render.py`, original vector artwork) is already in this branch's history.
- `scripts/mac/install.sh` (bundle without Resources or CFBundleIconFile) and how the Linux desktop entry is installed, if at all.


## Tickets
docket-lqi.26. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Generate the macOS `.icns` (all sizes 16 to 1024, @2x) and Linux PNGs (and SVG if the entry supports it) from `render.py`; commit the generated assets and a script or Make/just target that regenerates them; don't hand-edit outputs.
- Installer: copy the icon into `Docket.app/Contents/Resources`, set `CFBundleIconFile`, and touch the bundle so Finder refreshes; reinstall over an existing bundle keeps the icon. Test with the existing installer tests (scratch HOME, fake bundle) and a plist assertion.
- Linux: the desktop entry names the icon and installs it to the user icon theme path; test in a scratch HOME.
- Mac builds deny warnings; I can run the Mac CI workflow on request.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a660a81f1cc9f2ef82dfd91fafcdb0aa8bf3bfc0: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Ticket D, as pictured in docket-q-6238b231028e7bad (`docket-lqi.26/mac/stub.png`, `docket-lqi.26/linux/stub.png` on pr-assets a609d56a). Match those pictures exactly.


## Scope and boundaries
- Branch `feat/docket-lqi.26-app-icon` in worktree `~/dev/utils/docket-icon`, from the design art commit. Commit there; never push or open a pull request.
- Parallel builds touch Herdr reads, notices and step results; stay out of `crates/` except what the icon needs.
- Questions as `[docket-lqi.26 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.26 devserve up`; otherwise use the launch owner docket-icon. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.26/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-lqi.26 docket-q-6238b231028e7bad 6eaf0308bec0c3e24578332db43ccbb804fd7d9eadacd045a87a3970c6f15d95 Ticket D


## Done when
- Evidence: the generated icon set rendered on light and dark beside the picked picture, and a Linux launcher capture if the desktop can show one, in `builds/docket-lqi.26/evidence/manifest.json` (before = blank or none, after = Ticket D).
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-lqi.26 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
