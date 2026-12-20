# Brief: docket-u0h

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/resultstab on feat/docket-u0h-results-tab. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-opus-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-u0h`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-u0h --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- Stop only processes you started, by the PID you recorded when starting them. Never `pkill -f`, `killall` or a name pattern: it can kill another session's gate run.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-u0h question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-u0h/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-u0h/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-u0h images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-u0h/report-r4.md, not inside this worktree. Then run `hc send t2j6 "[docket-u0h report] ~/dev/utils/docket/builds/docket-u0h/report-r4.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-u0h with the owner's pick 'Results tab'. When a research build finishes, its ticket enters a Results to review state instead of closing. The window shows it in a new Results tab among the decision tabs: the note is readable in place and its sections can be commented on, with Send back with N comments and a split Accept button whose arrow offers Accept and file tickets, discuss, or park. Until the owner finishes the review, docket refuses follow-up work drawn from it: new tickets with a derived-from link, gap questions, briefs for its children and design rounds.


## This round
The owner picked "As built" on docket-q-9ab70292733a4a86. It covers all seven views: the five from the earlier pick plus `accepted-658-light` and `unreadable-1198-light`. Your loop's Design line now names it.

The integration branch moved nine merges, including the spinning Building glyph and the far PR link.
1. Run `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD` and resolve any conflicts.
2. Retake all seven before/after captures at the new tip. Keep the same change names in manifest.json, as a plain list of {change, before, after} rows, with Captured: <full tip> <full head>.
3. Confirm the views still match the approved pictures. The Building glyph now spins, so a frame angle differing is expected.
4. Locked gate, then report.

No other changes.

## Read first
- `AGENTS.md`; `docket show docket-u0h` with its Notes (the owner's three answers: research tickets only; children wait for the parent's review; a derived-from link the CLI checks).
- The design round's pack: `builds/docket-u0h/evidence/design-pack.md`, its statechart in `builds/docket-u0h/evidence/statechart/` (data, proposed status machine, review-flow rules, flows, copy table), and `builds/docket-u0h/evidence/cli-refusal.txt`. The approved pictures are the Results tab option under https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/ (review-1198-dark, review-658-light, comment-1198-light, next-658-dark, sent-back-1198-dark, accepted-658-light, unreadable-1198-light; file results-tab.png). They're also on disk under ~/dev/utils/docket-assets/docket-u0h/.


## Tickets
docket-u0h. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tight-spec` first, briefly: write `builds/docket-u0h/evidence/spec.md` from the pack (state table, rules, CLI refusals, window states and copy). Send it to me as `[docket-u0h question] spec at <path>` and wait for my OK before product code.
- `tdd` at the CLI seam (status transitions, refusals with exit 2) and the window seam (Results tab, comments, Send back, Accept split). Use the `principles` state-machine-skeleton with the repo's `docket-fsm` for the review state.
- `ux-critique` on real whole-window `Request::Shot` captures with made-up data, against the approved pictures. Write `builds/docket-u0h/evidence/manifest.json` entries {"change":"docket-u0h/<view>","before":"before-<view>.png","after":"after-<view>.png"} for each of the seven views. Before is the integration tip without your change.
- `verify-merge` if you touch question kinds, records or owner roles; `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Match the approved pictures. Anything a user sees beyond them is a question to me first.
- Docket only. Skill changes (dispatch research close-out stopping at review, proposals citing note sections) go to me as a list for the skills coordinator. Don't edit the skills repo.
- Owner actions (Accept, Send back, comments) are owner-only like Go, and are protected the way other owner records are.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-u0h devserve up`; otherwise use the launch owner resultstab. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-u0h/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-u0h docket-q-9ab70292733a4a86 db82cdfd06cb6ba8c3c246b1450a27d1b2453fa88182a6bdc359eb456e277d0b As built


## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-u0h --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-u0h report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-u0h --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/resultstab. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
