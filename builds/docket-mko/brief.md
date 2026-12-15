# Brief: docket-mko

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-parkproject on feat/docket-mko-park-project. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-mko --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-mko question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-mko/report.md, not inside this worktree. Then run `hc send t1fx "[docket-mko report] /home/rpmessner/dev/utils/docket/builds/docket-mko/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The owner can park a whole project: it leaves the top bar and gets no notices until he brings it back. Owner, 2026-12-14: "i am purposefully waiting on these, i do not want them to move forward, maybe we can put a parked state on an entire project until i am ready to work on it again and it will not show up in the top bar". Today such repos report `unreachable`, which reads as a fault, and their badges keep asking for attention.


## Read first
- `AGENTS.md`; `tickets/docket-mko.md` in this worktree (the full behaviour list is there and is the spec).
- `crates/docket-core`: user config (pins, limits), `coordinator.rs` (routes), `stalled.rs`, `capacity.rs`, notices. `crates/docket-window`: top bar, project picker, All projects, alerts. `crates/docket-cli`: `coordinator`, `stalled`, `capacity`, owner commands.
- `docs/specs/docket.md` on projects, pins, the picker and coordinators; `docs/specs/remote.md` R-numbers that mention projects.


## Tickets
docket-mko. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core and CLI seams (scratch config home, fake Herdr); rendered tests at 658 and 1198. `ux-laws` and `ui-patterns` for the picker group and wording. A small state table (active, parked) with the owner's two transitions.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner answers, 2026-12-14: pull requests of a parked project KEEP showing on the Pull requests tab (docket-q-e00a9dfae02ee9d1: "Yes: keep showing them"; this is not the recommendation in the ticket, follow his answer). A build already running is left running; parking only stops new work (docket-q-a3c9b053735463e7).
- Parked is owner state kept with pins and limits in user config, not in the repo. Only the owner sets and clears it: a window action on the project in the picker, and an owner command under the existing owner-flag rules. Agents cannot.
- While parked: not in the top bar, no badge, not in "+N more need you" or the All projects badge or panes (except its pull requests on the Pull requests tab, labelled with the project); listed in the picker under a Parked group where it can be opened and brought back; `coordinator --json` source `parked` with no address; no ready or question notices; not counted by `stalled` or `capacity` (a build already running there still counts as running); no "no coordinator" or stalled message.
- Tickets, Go marks and questions are untouched; bringing it back restores everything.
- JSON for the skills repo (`coordinator`, `stalled`, `capacity`): document in the README and list every new value in the report. The skills coordinator has work waiting on these names.
- Sibling docket-v4f (dead coordinator label falls back to the global coordinator) waits for this to merge; leave that rule alone.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `docs/specs/docket.md`, `README.md`. Tests use a temporary config home, scratch repos and fake Herdr; never the owner's real config (do not park his real projects). Do not edit the skills repo.
- Sibling builds in these crates: docket-8oi (`pickup.rs`, `stalled.rs`, `capacity.rs`: waiting_for_slot), docket-s1m (holds), docket-4bo.11 (remote window). Keep capacity and stalled changes to one filter each.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-mko devserve up`; otherwise use the launch owner docket-parkproject. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-mko/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The owner can park and bring back from the window and by command; an agent command is refused; tested.
- Rendered tests and before and after captures (made-up data) at both widths: a parked project with waiting items shows nothing in the top bar, sits in the Parked group, and its pull request still shows.
- `coordinator --json`, `stalled --json`, `capacity --json` and notices tested for a parked project.
- Spec decision added, README JSON documented, values listed in the report.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
