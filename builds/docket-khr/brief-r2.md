# Brief: docket-khr

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-addmachine on feat/docket-khr-add-machine. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-khr`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-khr --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-khr question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-khr/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-khr images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-khr/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-khr report] /home/rpmessner/dev/utils/docket/builds/docket-khr/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-khr: a plus button at the end of the machine strip opens a row inline under the strip where the owner types a name and an SSH address; docket asks Herdr to add the machine, checks it, and the new machine appears in the strip. The owner picked "Inline".


## Read first
- `AGENTS.md` (including "Herdr runs, docket records": Herdr owns the machine list; docket keeps no second list and must work without Herdr); the ticket (`docket show docket-khr` in the main checkout `/home/rpmessner/dev/utils/docket`).
- The approved pictures: `/home/rpmessner/dev/utils/docket-assets/docket-khr/<change>/inline.png` for open-658, open-1198, result-658, result-1198, and the mockup report `builds/docket-khr/report.md` in the main checkout (where the list comes from: `machines/transport.rs::directory` reads `hc machine ls --json`; `machines/view.rs` draws the strip; the add operation is `hc machine add --name NAME TARGET`).
- `hc --skill` (Other machines and files) and `hc machine add --help`, `hc machine --help`.


## Tickets
docket-khr. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- First, probe Herdr's real behaviour in isolation and write what you found in the report before relying on it: what `hc machine add` prints and exits with on success, on an unreachable target, on `needs_login`, on a duplicate name, and whether a failed add leaves an entry behind. Probe only with made-up names and an address that cannot resolve (for example a `.invalid` host) or a throwaway Herdr state if `hc` supports one; never a real other machine. If a failed add leaves an entry and Herdr offers a remove, remove only the entry your probe created; if there is no safe way to probe a case, say so under Not verified and ask me before guessing.
- `tdd` at the existing seams with a fake Herdr (as the machine tests do today): plus button present with zero, one and three machines and outside the scroller; row opens and closes (button, Escape); Add disabled for empty or partial input and while checking; the check is bounded and never interactive; failure shows a plain reason and keeps both entries; `needs_login` is reported as not connected with what to do, without launching a login; success only after a matching connected route appears in a fresh directory read; the current selection does not change; keyboard: Tab order through both fields and actions, Enter submits.
- State machine: the form's states (closed, editing, checking, failed, added) as a `docket-fsm` table with effects as data, per the house rule.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for each of the four change names, `before.png` (this worktree's base, same fixture and width) and `after.png`, offscreen with made-up data (machine names like "studio" and "laptop"), under `builds/docket-khr/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b4422b33346295466baadca6cd6e9e33575e0d7f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Inline" (docket-q-465fce1aa82f4c1a): a row under the strip that moves the desk down; fields and actions on one line at 658 and 1198.
- Removing or renaming a machine is out of scope.
- The form never asks for or stores a password or key, and never installs anything on the other machine.
- A failed check adds nothing. If Herdr itself keeps an entry after a failed add, stop and ask me rather than choosing between removing it and leaving it.
- Without Herdr the plus button is absent or disabled with a reason; Local still works.


## Scope and boundaries
- Allowed: `crates/docket-window/src/machines.rs`, `crates/docket-window/src/machines/`, the strip's caller in the view if the row needs a slot, a new fsm table, tests and capture fixtures, README lines on adding a machine, the spec paragraph for the machine strip.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- Do not connect to, read from or change any real other machine, and do not put any real machine, host or account name in a picture, file, test or message. The machine named work_mac in the live Herdr is off limits entirely: no command addressed to it.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-khr devserve up`; otherwise use the launch owner docket-addmachine. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-khr/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-khr docket-q-465fce1aa82f4c1a 10ed870992f07d0223e09e20d063d26516f977940a29d14dab07332108d3eef3 Inline


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Herdr probe findings, Evidence with the four pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-khr report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
