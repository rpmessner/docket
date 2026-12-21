# Brief: docket-a05

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/revisionmarker on feat/docket-a05-revision-marker. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-haiku-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-a05`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-a05 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-a05 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-a05/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-a05/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-a05 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-a05/report-r3.md, not inside this worktree. Then run `hc send t2j6 "[docket-a05 report] ~/dev/utils/docket/builds/docket-a05/report-r3.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-a05 with the owner's pick 'Marker'. When the installed docket command and the running window come from different revisions (command newer, window newer, or a revision unknown), an amber dot shows at the Local tab's corner. Clicking it opens a card with both revisions, the sentence for that case, and Relaunch to update. An outside press or Escape closes the card, and relaunching clears the dot. docket commands print one warning line on stderr when the running window is older than the command.


## This round
1. Pictures (required for publish). Use `docket ui shot` on your headless sway with isolated XDG dirs and made-up data, as you did in the mockup round. Take whole-window befores at the integration tip and afters at your head, at 1198 dark and 658 light, for:
   - CLI newer (amber dot, card open);
   - window newer (grey);
   - unknown (grey);
   - different revisions (grey, card open; this copy has no approved picture, so name it as its own change);
   - relaunch failed (card with the error).
   Write `evidence/manifest.json` with one change per state, named `docket-a05/<state>-<width>-<theme>`. The change names for the approved option must match the picked option's changes: check `docket question show docket-q-7dcc2c03654f09c5 --json` for the Marker option's change names and reuse them. Add `Captured: <tip SHA> <head SHA>` under Evidence, and run ux-critique on the afters.
2. CLI probe cost. Bound the window probe that now runs before most commands with a short timeout, at most 100 ms. Skip it when no window socket exists. Add a test that a socket which accepts and never answers doesn't delay the command beyond that bound. Report the measured added time per command with and without a window.
3. Relaunch. Verify it live in your headless sway only: start the window from your built binary, make the CLI newer by an install receipt in your sandbox data dir, press Relaunch to update, and confirm the new window's `docket ui state` source_sha. Resolve the relaunched binary the same way the CLI resolves itself, not by PATH lookup alone; say which path you used.
4. Rerun the locked gate and report.

## Read first
- `AGENTS.md`; `docket show docket-a05` in the main checkout `~/dev/utils/docket`, and the design round's pack `builds/docket-a05/evidence/design-pack.md` (copy for each case, the CLI warning line).
- The approved pictures, option tab: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/ (marker-rest-dark-1198, newer-dark-1198, newer-dark-658, older-dark-1198, unknown-dark-1198; file tab.png; before.png is the cleared window). They're also on disk under ~/dev/utils/docket-assets/docket-a05/.
- Where the window gets its own revision (`docket ui state` source_sha, the install receipt), the existing update pill (docket-iim) and its relaunch action, and the CLI's own build revision.


## Tickets
docket-a05. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the window seam (dot shown per case, card opens and closes, relaunch clears) and the CLI seam (one warning line only when the window is older; none when they match or no window is running).
- `ux-critique` on real whole-window `Request::Shot` captures with made-up data against the approved pictures. Write `builds/docket-a05/evidence/manifest.json` entries {"change":"docket-a05/<view>","before":"before-<view>.png","after":"after-<view>.png"} for the five views. Before is the integration tip without your change.
- `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 44217cb96627a5f0fa4bd619fd6576a6fd1ec3a3: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Match the approved pictures. Anything a user sees beyond them is a question to me first.
- The dot never covers or moves the tab row, and the card closes on an outside press like the footer menus.
- The CLI warning goes to stderr and never changes exit codes or JSON on stdout.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-a05 devserve up`; otherwise use the launch owner revisionmarker. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-a05/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-a05 docket-q-7dcc2c03654f09c5 327029c30fb38a7840adc73096a70a655cfaac74dab943cfaca61e1ba048c6d0 Marker


## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-a05 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-a05 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-a05 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/revisionmarker. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
