# Brief: docket-nwi.10

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/slotsettings on feat/docket-nwi.10-slot-settings. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-haiku-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-nwi.10`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-nwi.10 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-nwi.10 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-nwi.10/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-nwi.10/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-nwi.10 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-nwi.10/report-r2.md, not inside this worktree. Then run `hc send t2j6 "[docket-nwi.10 report] ~/dev/utils/docket/builds/docket-nwi.10/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The machine's [builds] global now means the total; add [builds] order; docket capacity text and JSON show total, guaranteed and shared; docket capacity set --owner sets the total and an owner command sets the order. Exactly as the ticket's Details and Acceptance say.


## This round
The coordinator's decisions are recorded as a note on docket-nwi.10 (`docket show docket-nwi.10`). In short:
1. Option (a). Update the pinned owner_commands list in crates/docket-cli/tests/guard.rs for `capacity set` and `capacity order`. In your report, name both as a guard-contract change for owner review in the PR. Include the exact diff that adds the same two commands to the dotfiles hook's built-in list (`~/dev/dotfiles/agents/claude-hooks/docket-owner.py` MINIMUM) for the dotfiles coordinator; don't edit dotfiles.
2. Reconcile now onto nwi.9's `docket_core::slots::SlotSettings` (merged at 5cf1ebd3). Rename your struct to a config type (for example `capacity::BuildSettings`: total Option<u32>, order, parked, caps). Add one tested conversion into `slots::SlotSettings`: listed projects first, then unlisted ones in repos order, each named by its prefix; caps become usize.
3. Merge the integration tip, run the locked gate, and report.

## Read first
- tickets/docket-nwi.10.md (Details and Acceptance are the contract)
- docs/specs/build-slots.md (decisions on total, guaranteed, shared and project order)
- docs/specs/build-slots.design.md (data view)
- the existing machine config editor and lock, and docket capacity's code and tests
- AGENTS.md


## Tickets
docket-nwi.10. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- tdd
- verify-before-claiming

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 44217cb96627a5f0fa4bd619fd6576a6fd1ec3a3: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- CLI and config only: no ranking, grants or window change (nwi.9 builds the rank in parallel; produce SlotSettings as a plain struct it can consume).
- Shared = total − unparked, never below 0; guaranteed = unparked count; shared is derived, never stored.
- No migration writes the order; only the owner's first set does.
- Malformed order is refused, not ignored; unrelated settings and comments survive an order write.
- Pick a plain owner command name for setting the order and say it in the report.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-nwi.10 devserve up`; otherwise use the launch owner slotsettings. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-nwi.10/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.10 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.10 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.10 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/slotsettings. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
