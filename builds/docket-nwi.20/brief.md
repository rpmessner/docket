# Brief: docket-nwi.20

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/jevscores on feat/docket-nwi.20-jev-scores. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-opus-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-nwi.20`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-nwi.20 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-nwi.20 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-nwi.20/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-nwi.20/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-nwi.20 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-nwi.20/report.md, not inside this worktree. Then run `hc send t2j6 "[docket-nwi.20 report] ~/dev/utils/docket/builds/docket-nwi.20/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
At Go, and again if the body changes before start, score an opted-in project's ticket once with Jev (two Choice questions: model needed, size bucket) behind one scorer interface with a fake for tests; store the score beside the Go mark; ranking reads only stored scores. Exactly as the ticket's Details and Acceptance say.


## Read first
- tickets/docket-nwi.20.md (Details and Acceptance are the contract)
- docs/specs/build-slots.md (decisions on Jev scores, the 0.55 threshold, opt-in)
- builds/docket-nwi.2/report.md (TypeSafe API: POST /v1/systemone, Choice shape, pinned model IDs, errors, key env names)
- crates/docket-core slots module (nwi.9: Job.size, Size::Medium default) and where Go marks are stored
- AGENTS.md


## Tickets
docket-nwi.20. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- tdd
- codebase-design
- verify-before-claiming

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Secrets: machine settings hold the opt-in list and a path to a key file (the owner keeps secrets under ~/.ssh), never the key itself. Never print, log or store the key; never put a key path or value in a tracked file or test fixture.
- No key, no key file, or project not opted in: make no request and send no ticket text; the ticket ranks medium.
- Pin a versioned Jev model ID in settings or a constant and record it in each score.
- One request with both questions; a 5 s total deadline including retries; any error or timeout means no score, Go still succeeds.
- Tests use the fake scorer only. No live call to TypeSafe from tests or the gate. A live call is the owner's to try after install.
- Ranking (nwi.9's Size tier) reads the stored score; nothing is scored at slot time.
- Name the exact machine-setting keys in your report so the coordinator can file the owner's key step.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-nwi.20 devserve up`; otherwise use the launch owner jevscores. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-nwi.20/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.20 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.20 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.20 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/jevscores. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
