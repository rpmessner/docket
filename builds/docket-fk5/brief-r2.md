# Brief: docket-fk5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-oldlauncher on fix/docket-fk5-old-launcher. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-fk5`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-fk5 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-fk5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-fk5/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-fk5 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-fk5/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-fk5 report] ~/dev/utils/docket/builds/docket-fk5/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-fk5 as the owner picked (Retry): when Start coordinator meets a coordinator-start too old for `--pair`, docket retries without `--pair`, the coordinator starts, and one quiet footer line says "Chat not started: update coordinator-start for paired sessions." Any other launcher failure shows the launcher's diagnostic line, never its usage line.


## Read first
- `AGENTS.md`; `docket show docket-fk5` in the main checkout `~/dev/utils/docket`.
- `builds/docket-fk5/report.md` there: the design round and the picked Retry pictures (Image lines) for footer-658, footer-1198 and other-failure-658.
- `crates/docket-window/src/connection/start.rs` (exit-2 fallbacks for `--global`, `--fresh`, `--expect`) and the launcher tests in `input_tests/wake.rs`.


## Tickets
docket-fk5. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with a stub launcher next to the existing `--fresh`/`--expect` tests: an argparse-style exit 2 naming `--pair` retries once without it and starts a repo coordinator, then shows the quiet line; a launcher failing otherwise shows argparse's `error:` line (the last stderr line starting with the program name or `error:`), not the usage line; no retry loop.
- Rendered window tests (`Request::Shot`) at 658 and 1198 of the picked states; compare with the pictures.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against d04e9625fa3cab186369748b4a7f6b909fc1b1c9: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner pick: Retry (docket-q-ff38f8772775fd80). Wording exactly as pictured.
- Retry only when the failure is the missing `--pair` flag; other exit-2 cases keep their own fallbacks.
- The quiet line clears when a later Start succeeds with `--pair`.


## Scope and boundaries
- Branch `fix/docket-fk5-old-launcher` in worktree `~/dev/utils/docket-oldlauncher`, from the integration tip. Commit there; never push or open a pull request.
- Other builds running: docket-21m (far tab, `machines/`), docket-8i6.4 (coordinator line); 8i6.4 changes the footer coordinator line too. Keep to `connection/start.rs`, its message, and tests; ask me before touching the footer layout.
- Never run a real coordinator-start; stubs only.
- Questions to me as `[docket-fk5 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-fk5 devserve up`; otherwise use the launch owner docket-oldlauncher. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-fk5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-fk5 docket-q-ff38f8772775fd80 6ebbfc9a4ec2d63850bfb17538bc48c500d52a62cc2442eea93d4a6b9079c62a Retry


## Done when
- `builds/docket-fk5/evidence/manifest.json` lists today and after at 658 and 1198 for the footer and other-failure at 658.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-fk5 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
