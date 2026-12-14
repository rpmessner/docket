# Brief: docket-eol

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-macsetup on feat/docket-eol-mac-setup. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-eol --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-eol question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-eol/report.md, not inside this worktree. Then run `hc send t1fx "[docket-eol report] /home/rpmessner/dev/utils/docket/builds/docket-eol/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The owner can run one guided script that takes the far machine `work_mac` from "docket command line installed, nothing configured" to "its docket answers for his real repos", so the remote window (docket-4bo.6) has real content to show. The script does only what he must do or decide himself, explains each step, checks the result, and can be re-run safely.


## Read first
- `AGENTS.md`, `tickets/docket-eol.md`, `tickets/docket-4bo.md` and `tickets/docket-4bo.5.md` in this worktree.
- The `wizard` skill: it defines the shape of the script.
- `docket --skill` (sections "Onboard a repo" and "Window notifications": the config file, `repos`, `docket init`, `docket repo request`) and `README.md` on setup.
- `/home/rpmessner/dev/utils/docket/builds/docket-4bo.1/report.md` for how far commands run (`hc exec --on work_mac`, `hc run --on work_mac`).


## Tickets
docket-eol. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `wizard` (required). `writing-for-people` for the on-screen text: the owner marked an earlier set of steps "hard to follow", so each step says what will happen, why, and what he should see.
- No tdd seam. Verify by running the script against a scratch HOME on this machine (separate XDG config, data and state folders at literal paths, scratch git repos), including a second run to show it changes nothing.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1904e49e6443b505d673bfee2fac018b889a998f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Facts, checked 2026-12-14: `work_mac` is connected in Herdr; `hc`, `herdr-app` and `docket` are on its login PATH; it has no docket config file; its only docket repo is its clone of docket (on the integration branch), with no store folder.
- The owner's docket config is his file: the script writes it only when he runs the script and confirms, never the build. The script never overwrites an existing config without showing the change and asking.
- The script asks him which repos to list; it may offer the folders it finds that already have a `docket.toml`, and say which found repos are not on docket yet (onboarding those is a separate decision: explain it in one line, do not do it).
- Checks at the end, each with a plain pass or fail line: `docket check` in each listed repo, `docket ready --go --json` and `docket question ls --json` answer, and the same two answer from this machine through `hc exec --on work_mac` when run from here.
- Decide and justify where the script runs: on the Mac in a Herdr terminal he can see (`hc run --on work_mac`), or from this machine driving the Mac through `hc exec`. Recommendation: on the Mac in a visible Herdr terminal, so prompts and logins are his.
- You may read the Mac with `hc exec --on work_mac` (folder names, versions, `docket help`). You do not write anything on the Mac and do not run the script there: the owner does.
- If something only he can decide blocks the script's design (for example whether work repos may be listed at all), ask the coordinator.


## Scope and boundaries
- The script lives in this repo, but not under `scripts/` or `guard/` (protected). Pick a home that fits the repo's layout and say why in the report; add a short README section pointing at it.
- The repo is public. Nothing private about the Mac goes into a tracked file, a commit message or a capture: no user name, host name, address, or work repo names. Use `work_mac` and placeholders. The script discovers paths at run time.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Commit hooks must pass; never `--no-verify`. A guard refuses shell that writes files to destinations it cannot read: write files with your file tool.
- No changes to docket's Rust code. If the script needs a docket command that does not exist, report it.
- The ticket files in this worktree are already the right version. Do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-eol devserve up`; otherwise use the launch owner docket-macsetup. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-eol/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The script exists, passes `bash -n` and `shellcheck` if installed, and follows the wizard skill's shape.
- A transcript of a full run against the scratch HOME, and of a second run that changes nothing, is saved under `/home/rpmessner/dev/utils/docket/builds/docket-eol/evidence/` and summarized in the report.
- The script runs under the Mac's stock shell tools: state how you checked (for example versions read through `hc exec`, no GNU-only flags).
- The gate (`RUST_TEST_THREADS=4 scripts/gate.sh`) exits 0.
- A `## Try it` block: the exact command the owner runs, what each step will ask him, and what the final check lines look like when it worked.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
