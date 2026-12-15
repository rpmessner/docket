# Brief: docket-9fj

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-workbranch on feat/docket-9fj-work-branch. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-9fj`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-9fj --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-9fj question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-9fj/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-9fj images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-9fj/report.md, not inside this worktree. Then run `hc send t1fx "[docket-9fj report] /home/rpmessner/dev/utils/docket/builds/docket-9fj/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-9fj: a project can name the branch its work lands on in a tracked setting, and agents read it with one JSON command. Docket's work goes to an integration branch that reaches main in batches; the skills close-out scripts assume the default branch and so cannot publish docket builds (their ticket sk-h7n waits on this read). Projects without the setting behave as today.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-9fj` in the main checkout `/home/rpmessner/dev/utils/docket`).
- How the repo's tracked `docket.toml` is read today (find its loader in `crates/docket-core`), and how the CLI prints per-repo JSON (`crates/docket-cli/src/` — `capacity.rs`, `output.rs`, `help.rs`, `skill.txt`).
- How the default branch is found today, if anywhere (search for `default_branch`, `symbolic-ref`, `origin/HEAD`).


## Tickets
docket-9fj. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam with temporary Git repositories and a local bare remote: setting absent prints the default branch for both fields; setting present and on the remote prints it; setting names a branch the remote lacks exits non-zero with a clear sentence naming the branch and the file; no remote, or no resolvable default branch, is a clear refusal, not a guess.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 9babb24f73a3c7a011eb3f41b845677c18737107: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The setting is tracked in the repository's `docket.toml` (key `work_branch`), changed only by pull request; never in the machine's `config.toml`.
- One read: propose the exact command and field names to me with `hc send` BEFORE implementing (my starting point: `docket branch --json` printing `{"work_branch": "...", "default_branch": "..."}` for the current checkout; if an existing per-repo read is a better home, say which and why). I relay it to the skills coordinator, who consumes it.
- The remote check uses the locally cached remote refs; the command does not fetch.
- This build also sets `work_branch` for docket itself to `feat/docket-dnc.37.3-split-desk` in `docket.toml`.
- Nothing in the window changes.


## Scope and boundaries
- Allowed: the setting's loader in `crates/docket-core`, the CLI command, help and `skill.txt`, tests, `docket.toml`, and the README or spec line that documents settings.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-9fj devserve up`; otherwise use the launch owner docket-workbranch. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-9fj/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it with the exact command and output, a "For skills" section with the command, fields and refusals, review, Not verified, commits) is sent as `[docket-9fj report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
