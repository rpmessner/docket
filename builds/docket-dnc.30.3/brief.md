# Brief: docket-dnc.30.3 — Wake the coordinator when a go ticket becomes ready or a pull request merges

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-wake on feat/docket-dnc.30.3-wake-ups. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.3/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.3 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.3/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 2c39fa6434e0b2ba221190ac45c6fc5ade474cd4 (local branch chore/docket-dnc.30-tickets-2: current main plus ticket closures). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The coordinator is told, without Ryan typing in chat, when there is approved work to start: a go ticket became ready, or a pull request merged. Read `docket show docket-dnc.30.3` including its note; the acceptance list is the contract. Siblings running now: desktop notifications (docket-dnc.30.6, new-item detection in the window and per-repo coordinator config), a pull request card, a build limit.

## Read first
AGENTS.md; `docket show docket-dnc.30.3`; builds/docket-dnc.30.1/report.md (go marks, `ready --go`); builds/docket-dnc.30.5/report.md (the 60 s background pull request read); how answer and approval notices are sent today (guarded full text for idle or working terminals, fixed id-only line for done or error ones; failures visible); spec decisions 22b and 22c; builds/docket-dnc.30.6/brief.md (the sibling adds a per-repo coordinator address: read the address through one function so the two merge cleanly, and if that function does not exist yet use the global `coordinator` key behind your own small function).

## Decisions already made
- Ryan decided (question docket-q-88cb5775a9e6d011): the docket window notices merges while it is open; no background service.
- Go: when Ryan sets a go mark in the window or by command and that makes one or more tickets ready-and-approved, send the coordinator one notice listing them. Also when a ticket closes or a dependency clears and that newly puts a go ticket in the queue (detected on the window's normal reload). One notice per ticket entering the queue, not repeated while it stays there.
- Merge: a pull request the window had listed that is gone from the open list is checked once with `gh` for its state; merged sends "[docket] <repo> #<n> merged: <title>"; closed without merge sends that fact. Off the UI thread, coalesced with the existing reader.
- Notices use the existing guarded send path and its two forms; fixed-form lines only, never free text from a pull request title beyond the title itself, length-capped. No notice when no coordinator is configured; say so in the window log.
- The window never launches anything and stores no live state beyond what is needed not to repeat a notice in one run.
- Explicit small state table for "seen in queue" and "seen pull requests" per the house state-machine rule.

## Done when
Acceptance in the ticket except Ryan's own check; tests with a recording fake sender and stub gh cover: go mark set, dependency cleared, no repeat, merged, closed unmerged, no coordinator, send failure; a scratch window with stub hc shows the sent lines; `scripts/gate.sh` passes.

## Parallel work
Other builds are running on the same base: desktop notifications (docket-platform, new-item detection, config) and one sibling below. Keep edits to shared files (navigation tables, config parsing, skill text, catalog help) minimal and additive; expect to merge main before close-out. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. The boundary test crates/docket-platform/tests/boundary.rs is pinned by checksum: do not change it; if you believe you must, stop and ask the coordinator.

## Skills
tdd at the existing seams; verify-before-claiming; code-review (Standards, Spec) against the base.

## Report back
What changed, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.30.3/evidence/ in the main checkout (before/after pairs cropped to what changed, one full window, stub data only, a caption each). Scratch windows on workspace 15 silent, closed and verified. Then send the report path.
