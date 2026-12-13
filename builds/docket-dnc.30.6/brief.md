# Brief: docket-dnc.30.6 — Desktop notifications for things waiting on Ryan

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-notify on feat/docket-dnc.30.6-desktop-notifications. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.6 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.6/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.6 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.6/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 61a704edc4a2b4f9c708cd2c8e7c51941c4bd67d (local branch chore/docket-dnc.30-tickets-2: main with the platform seam, plus the Approve ticket fix of pull request 52). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
While the docket window is open, Ryan gets a desktop notification when something starts waiting on him (a new question, a pull request to approve), without touching docket. Read `docket show docket-dnc.30.6` including its notes.

## Read first
AGENTS.md; `docket show docket-dnc.30.6`; docs/platform.md and crates/docket-platform (the seam; notifications are its first new interface); builds/docket-dnc.30.7/report.md; builds/docket-dnc.30.5/report.md (the 60 s background pull request read); how question badges learn of a new question; spec decisions 22b and 22c; the Omarchy skill text on notifications if present (`~/.claude/skills/omarchy/SKILL.md`, read only).

## Decisions already made
- Interface in docket-platform, named for what docket needs (notify: title, body, a stable key for replacing or de-duplicating, urgency normal). Linux backend: probe what this machine offers before choosing. Prefer the freedesktop notification service over the session bus if an existing dependency already gives D-Bus access; otherwise run `notify-send` (check it exists; Omarchy ships a notification daemon). No new external dependency without asking the coordinator first. Sending never blocks the UI thread and failure is logged, never fatal.
- The boundary test is pinned by checksum in scripts/guard-text.sh (protected). If the new backend needs API names added to crates/docket-platform/tests/boundary.rs, make the test change, do NOT edit the script, and report the new sha256 so the coordinator can ask Ryan; until then your gate run will fail at that one line: say so plainly in the report instead of working around it.
- What notifies: a question that becomes open while the window is running; a pull request that newly appears as waiting. One notification per item, keyed so a repeat read does not repeat it. At startup: at most one summary ("3 questions, 2 pull requests waiting") and only if anything waits. Nothing when the item was created by an action in the window itself. Not suppressed when the window is focused on another screen; suppressed only if he is looking at that very item's screen and repo.
- Text: title "docket · <repo>", body the question title or "#<n> <pull request title>". No private content beyond those titles.
- Config: `notifications = false` in the window config turns it off; default on.
- Per-repo coordinator (ticket note): config accepts a per-repo coordinator address that overrides the global `coordinator`; approval and answer notices use it. Keep the existing global key working. Choose the config shape that fits the current file (it has `repos = [...]` and `coordinator = "t1"`), keep it backward compatible, document it in the skill text and spec.
- State mechanics (seen items, startup summary, suppression) as a small explicit table per the house state-machine rule if it has more than trivial state.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Skills
tdd with a recording fake backend behind the seam (no real notifications in tests); verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Acceptance in the ticket except Ryan's own check; tests cover new question, new pull request, no repeat, startup summary, self-caused, config off, backend failure, per-repo coordinator; a real notification raised from a scratch window on workspace 15 silent (stub gh, scratch repo) and captured or its delivery shown from the notification daemon's own listing; windows closed and verified.

## Report back
What changed, backend chosen and why, config shape, tests, commit SHAs, gate tail (and the boundary checksum if it changed). Captures as PNG under builds/docket-dnc.30.6/evidence/ in the main checkout. Then send the report path.
