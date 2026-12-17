# Brief: docket-8i6.4

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-initline on feat/docket-8i6.4-initiative-line. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-8i6.4`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-8i6.4 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-8i6.4 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-8i6.4/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-8i6.4 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-8i6.4/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-8i6.4 report] ~/dev/utils/docket/builds/docket-8i6.4/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-8i6.4 as the owner picked (Follows): the window's coordinator line follows the selected initiative, and the Board and Work approvals show who covers each initiative.


## Read first
- `AGENTS.md`; `docket show docket-8i6.4` and `docket show docket-8i6` in the main checkout `~/dev/utils/docket`; `docs/specs/epic-coordinators.md` (decisions 5, 6, 15 and the initiative coordinator lifecycle table).
- `builds/docket-8i6.4/report.md` there: the design round, with the picked Follows pictures (Image lines) for line-658, line-1198, coverage-658 and coverage-1198. Build to those pictures.
- Scoped lookups from pull requests 276 and 281 (`Config::initiatives`, `Config::link_for`, the routing resolver), today's coordinator line and paired chat (pull request 278).


## Tickets
docket-8i6.4. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd`: the coverage state per initiative (own live, ended with repo covering, none with Start, two coordinators) as a pure function over scoped coordinators, with the conflict rule from the spec's lifecycle table.
- Rendered window tests (`Request::Shot`) at 658 and 1198 for the four pictured states; `ux-critique` on the captures before reporting.
- If the line's actions form a state machine, declare it in `docket-fsm`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 77056ae8f48a9d3f01ead852116f563c9a156277: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner pick: Follows (docket-q-accc9f241bff8843). One coordinator line; it names the selected initiative and offers Focus (live), Resume coordinator (ended, repo covers it), Start (none), or the two-coordinators recovery line. The repo coordinator is reached by selecting an epic it covers, or when nothing initiative-scoped is selected.
- Wording as pictured: chips `Own coordinator · Live`, `Ended · Repo covers it`, `Two coordinators · Repo covers it`, `Covered by the repo coordinator`; same wording in the line and in Work approvals. Names, never terminal addresses.
- Start on an epic starts that initiative's coordinator with the scope from pull request 276; no chat session per initiative (decision 5).
- Fallback never becomes the initiative's Focus target.


## Scope and boundaries
- Branch `feat/docket-8i6.4-initiative-line` in worktree `~/dev/utils/docket-initline`, from the integration tip. Commit there; never push or open a pull request.
- Other builds running: docket-21m (far tab layout, `machines/`), docket-8i6.3 (pending notices, `wake/`), docket-4bo.17, docket-lqi.10, docket-lqi.17, docket-vsi. Ask me before touching their files.
- Never start a real coordinator; scratch stores and a fake Herdr only.
- Questions to me as `[docket-8i6.4 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-8i6.4 devserve up`; otherwise use the launch owner docket-initline. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-8i6.4/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-8i6.4 docket-q-accc9f241bff8843 e03a9f634591e1062e51a3b272aa361761e9984d32a0378462e80c2d8185de2c Follows


## Done when
- `builds/docket-8i6.4/evidence/manifest.json` lists today and after captures at 658 and 1198 for each of the four pictured changes, with made-up data of realistic length; the report compares each after with its picked picture and lists any difference.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-8i6.4 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
