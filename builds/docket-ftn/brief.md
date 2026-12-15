# Brief: docket-ftn

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-localsetup on feat/docket-ftn-local-setup. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-ftn --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-ftn question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-ftn/report.md, not inside this worktree. Then run `hc send t1fx "[docket-ftn report] /home/rpmessner/dev/utils/docket/builds/docket-ftn/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Setting up docket on a machine is done on that machine, with one command. Owner, 2026-12-14, setting up a second machine: the config file and folder did not exist, and the only guided route was a script run from another machine. "why would you write an onboarding script that runs from a remote machine?" He ended up writing the config by hand.


## Read first
- `AGENTS.md`; `tickets/docket-ftn.md` in this worktree.
- `setup/work-mac.sh` and the README setup section; `crates/docket-cli` repo commands (`repo request`, `repo add` and the owner flag rules); `crates/docket-core` config loading and writing, and what `docket` does today with no config.
- `docs/specs/docket.md` on config, repos and owner commands; `docs/specs/remote.md` for what the far side must provide.


## Tickets
docket-ftn. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam with a temporary home and a scratch git repo: no config; config present with other settings; checkout already listed; not in a checkout.
- `ui-patterns` for the command's messages.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ef4412100a67f01591d664a8adebcd3f123a2ff4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- One local owner command, run inside a checkout, creates the config if missing and adds this checkout to its repo list. Idempotent. Prints what it wrote and where, runs the same checks as `docket check` and reports. Needs no window, no Herdr, no other machine.
- It is an owner command under the existing owner rules (same flag and refusal for agents as other owner commands). Pick the name by the existing command grammar and say why in the report; prefer extending an existing verb over a new top-level one.
- An existing config keeps every other setting, comment and ordering it can; never rewrite what it does not need to.
- `docket` commands that need a config and find none say so and name the setup command, with exit 2. No silent empty output.
- No machine name is hard-wired anywhere in the setup path. `setup/work-mac.sh`: remove it, or reduce it to a generic check, run from the window machine, that a named far machine answers; README setup section rewritten around the local command.
- Works on Linux and macOS (config location per platform through the existing platform crate; no new platform names outside it).


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-platform/` (not its boundary test), `setup/`, `README.md`, `docs/specs/docket.md`, `docs/specs/remote.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- Tests use a temporary home and scratch repos at literal paths; never the real user config or this clone's stores. Never run the new command against the real home.
- Do not contact any other machine. This repo is public: no machine, host, account or repo names from the owner's other machine anywhere; the only name allowed for it is `work_mac`, and the setup path must not contain even that.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-ftn devserve up`; otherwise use the launch owner docket-localsetup. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-ftn/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The four cases above are tested; running twice changes nothing.
- The no-config message is tested.
- README and spec updated; no hard-wired machine name in the setup path.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner that he can run in a temporary home without touching his real config, plus the one line he would run on a new machine.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
