# Brief: docket-dpw

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-workbranch2 on feat/docket-dpw-work-branch-remote. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-dpw`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-dpw --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-dpw question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-dpw/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-dpw images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dpw/report.md, not inside this worktree. Then run `hc send t1fx "[docket-dpw report] /home/rpmessner/dev/utils/docket/builds/docket-dpw/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-dpw: `docket branch --json` reads `work_branch` from `docket.toml` as it stands on the remote's default branch (the locally cached `origin/<default>` ref), not from the working tree, so the answer is the same in the main checkout and in every worktree, and a build cannot change it by editing the file on its branch. The owner picked "On main, read from GitHub's copy of main" (docket-q-69a0827548d3c3fe).


## Read first
- `AGENTS.md`; the ticket (`docket show docket-dpw` in the main checkout `/home/rpmessner/dev/utils/docket`); `builds/docket-9fj/report.md` there (how the command was built: `crates/docket-core/src/config.rs` `Branches`, the CLI `branch` command, its tests, README and spec lines).


## Tickets
docket-dpw. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam with real temporary git repositories and a local bare remote (as the 9fj tests do): setting present on the remote default branch and absent in the working tree → the integration branch; setting edited or added only in the working tree or on a feature branch → ignored; unset on the default branch → both values are the default branch; the named branch missing on the remote → exit 2 with `error: <path>: ...` as now; no `origin` → the existing refusal; `origin/<default>` has no `docket.toml`, or one that does not parse → decide and test (unreadable or unparsable is a refusal that names the file at the ref; a missing file means unset); a detached HEAD and a worktree both answer the same as the main checkout.
- No network: read the cached ref with git plumbing through the existing git seam; do not fetch.
- Check and report: does docket as built on `origin/main` today tolerate a `work_branch` key in `docket.toml` (build or inspect main's `Config`; if it rejects unknown keys say so loudly, because the setting must be merged to main while older installs exist).
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against eeeefc11849af2fe92570869cc8eb4d13b2c4b0b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- JSON shape and exit codes do not change: `work_branch`, `default_branch`; exit 2 with `error: <path>: ...` on refusal. The skills scripts already read this.
- Only `work_branch` is read from the remote default branch. Every other setting in `docket.toml` (prefix, docs, advisory checks) is still read from the checkout.
- Leave `work_branch = "feat/docket-dnc.37.3-split-desk"` in this branch's `docket.toml` (it reaches main with the next batch); I open the separate one-line pull request into main myself after this is built. Do not touch main.
- The answer is as fresh as the last fetch; say so in the README and the command's help.


## Scope and boundaries
- Allowed: `crates/docket-core/src/config.rs` and the git seam it uses, the CLI `branch` command and its tests, `crates/docket-cli/src/skill.txt` if it describes the command, README and `docs/specs/docket.md` lines on the setting.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-dpw devserve up`; otherwise use the launch owner docket-workbranch2. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-dpw/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (what changed, the finding about main's tolerance of the key, evidence, review, Not verified, commits) is sent as `[docket-dpw report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
