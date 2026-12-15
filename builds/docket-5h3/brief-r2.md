# Brief: docket-5h3

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-advisory on feat/docket-5h3-advisory-checks. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-5h3`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-5h3 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-5h3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-5h3/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-5h3 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-5h3/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-5h3 report] /home/rpmessner/dev/utils/docket/builds/docket-5h3/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-5h3: a failed advisory check (the Mac job to start with) shows on the pull request card as a warning line and does not stop the owner approving, as he decided ("Warn only", docket-q-299600a98dbe1686) and pictured ("Warning line"). Today any failed check makes the card Failing with Approve unavailable.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-5h3` in the main checkout `/home/rpmessner/dev/utils/docket`).
- The approved pictures: `/home/rpmessner/dev/utils/docket-assets/docket-5h3/<change>/line-*.png` for warn658, warn1198, both658, both1198, running658, running1198, and the mockup report `builds/docket-5h3/report.md` in the main checkout.
- `crates/docket-window/src/pulls/decision.rs` (the state machine: Failing, Conflicts, MissingEvidence, Checking), `pulls/view.rs`, `crates/docket-core/src/forge.rs` (the check rollup), `crates/docket-cli/src/pull.rs` and the core approval path behind `docket pull show --json`, and the repo's tracked `docket.toml` loader.
- The `verify-merge` skill in this repo (`.claude/skills/verify-merge`): read it before touching anything the approval record or `docket pull show --json` depends on.


## Tickets
docket-5h3. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at these seams: the rollup split into required and advisory by check name from the tracked setting; the decision table (advisory failed + rest green: approvable; advisory failed + required failed: Failing; advisory running + rest green: approvable, shown as running; required running: Checking as today); headless window tests for the row and open card at 658 and 1198 that click Approve with an advisory failure; the coordinator notification sent once per pull request head and check.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report. `ui-patterns` for the line's wording.
- Evidence: for each of the six change names, `before.png` (this worktree's base, same fixture and width) and `after.png`, offscreen with made-up data, under `builds/docket-5h3/evidence/<change>/` in the main checkout; every file unique; none identical to a mockup. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 86b7fa1461e1aaced386c443807f9809827cf7df: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Warning line" (docket-q-93b7dae0a03a4173): a line in the warning colour, "NAME failed · Does not block approval", with a link to the run, on the list row and in the card; a blocking failure is a red line of the same shape, "NAME failed · Blocks approval". "Coordinator notified to file a ticket." under an advisory failure. A card with every check green is unchanged.
- Which checks are advisory is a tracked setting in the repository's `docket.toml` listing check names (propose the key to me before implementing; starting point `advisory_checks = ["mac"]` matched against the check or job name exactly). Everything not listed blocks as today. This build sets it for docket's Mac job.
- The merge guard and what counts as the owner's approval do not change; `docket pull show --json` gains nothing that could authorize a merge. If the approval path must change for Approve to be offered, stop and tell me first.
- The notification goes by the existing coordinator wake route; no new delivery mechanism.


## Scope and boundaries
- Allowed: `crates/docket-window/src/pulls/`, the rollup and setting in `crates/docket-core`, tests and capture fixtures, `docket.toml`, the spec paragraph on pull request checks.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- Another build (docket-9fj) is adding a `work_branch` key to the same `docket.toml` and its loader; keep your change to that file and loader small and expect to merge.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; no real approvals, no owner flag, no real pull requests.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-5h3 devserve up`; otherwise use the launch owner docket-advisory. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-5h3/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-5h3 docket-q-93b7dae0a03a4173 05e12d4ed421570ba30816e9fbc731408353de6b97f7b5a8ee6e3b97220b77c8 Warning line


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the six pairs, differences from the mockups, a "For skills" section if any JSON changes, review, Not verified, commits) is sent as `[docket-5h3 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
