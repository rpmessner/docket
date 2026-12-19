# Brief: docket-hp7.2

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-verifyverbs on feat/docket-hp7.2-design-verify-verbs. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-hp7.2`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-hp7.2 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-hp7.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-hp7.2/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-hp7.2 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-hp7.2/report.md, not inside this worktree. Then run `hc send t1fx "[docket-hp7.2 report] ~/dev/utils/docket/builds/docket-hp7.2/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-hp7.2: docket itself verifies (a) a four-part Design line against the answered design question and (b) a design pull request body file against the picked option's changes for a base and head, as read-only CLI verbs. Today `launch.py` and `closeout.py` (dispatch skill) do both with their own parsers.


## Read first
- `AGENTS.md`; the ticket and its epic (`docket show docket-hp7.2`, `docket show docket-hp7`).
- Read only, another repository: `~/.agents/skills/dispatch/scripts/launch.py` lines about 129-168 (Design line check) and `closeout.py` lines about 151-258 (body parser: Tickets, Design, Visual change lines, `Captured: <base> <head>`, the Change/Before/After table) and 283-332 (when it is checked).
- docket's own code for the same facts: `crates/docket-core/src/` design review (`design_review.rs`, `design_options`, the window's pull request checklist in `crates/docket-window/src/pulls/checklist.rs` and whatever core function feeds it), `forge.rs`, and the `pull show` command.
- Real examples: `builds/docket-{l4f,qy5,ho9,7vd,3v5,bmw}/pr.md` in the main checkout are six bodies that were published and approved on 2026-12-15.


## Tickets
docket-hp7.2. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- The window already decides whether a pull request's design evidence is complete. The new body check must call the same core functions, not a third copy; if the window's logic lives in the window crate, move the pure part into core first with its tests unchanged.
- Verbs (names are yours to propose; keep to the CLI's existing style and help format): verify a Design line (ticket, question, proposal hash, option) and print what is wrong; check a body file for given tickets, base and head and print each gap in the same words the window's checklist uses. JSON output with a stable shape; exit 0 only when complete.
- Tests: the six real bodies pass against fixtures shaped like their questions; one failing example per rule (wrong hash, option not picked, missing change row, picture URL not at a full commit, Captured line naming another head, a change without a Visual change line).
- Do not edit the skills repository. End the report with the mapping from each Python check to the new verb and field.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk for approval logic: read the `verify-merge` skill's notes on what must not weaken).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against e8a700d4fa678c1c11b7b86f750b441e4fdb7342: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The rules do not change; this moves where they are evaluated. Nothing here approves anything or writes a record.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/` only to call a moved function, their tests, `docs/` for the verbs' contract.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If a Cargo line must change, stop and send me the exact line.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-hp7.2 devserve up`; otherwise use the launch owner docket-verifyverbs. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-hp7.2/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean and committed, and the report has the mapping and the test list, sent as `[docket-hp7.2 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
