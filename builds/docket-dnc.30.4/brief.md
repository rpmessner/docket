# Brief: docket-dnc.30.4 — A limit on running builds, set by Ryan

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-limit on feat/docket-dnc.30.4-build-limit. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.4 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.4/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.4 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.4/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 2c39fa6434e0b2ba221190ac45c6fc5ade474cd4 (local branch chore/docket-dnc.30-tickets-2: current main plus ticket closures). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Ryan sets how many builds may run at once; the coordinator reads it before starting go work, and the window shows the limit against what is running. Read `docket show docket-dnc.30.4` for the acceptance list; it is the contract. Sibling build: a pull request card in the window (drawer, Markdown rendering).

## Read first
AGENTS.md; `docket show docket-dnc.30.4` and `docket show docket-dnc.30.1` (go marks, `ready --go`); builds/docket-dnc.30.1/report.md; the spec's "Herdr runs, docket records" boundary and decision 22b (docket may read Herdr `ticket=<id>` labels and must work without it; it stores no live state); how the window config is read; the skill text.

## Decisions already made
- The limit is Ryan's setting: stored in the window config file (global number, optional per-repo override), changed by a command that requires `--ryan` like `go`, and by a control in the window. Agents are told never to change it.
- Running builds are counted live from Herdr terminals carrying a `ticket=<id>` label (through `hc`, off the UI thread, tolerant of hc missing: then the count is unknown and shown as such, never as zero).
- One read-only command for coordinators, JSON first: limit, running (with ids), remaining, and the next go tickets that fit, e.g. `docket ready --go --capacity` or a `docket capacity` verb: choose what fits the catalog and say why. docket never launches anything.
- Window: a small "builds 2/3" indicator where it fits the existing bar, no new screen.
- Default when unset: say so (no limit configured) rather than inventing a number.

## Done when
Acceptance in the ticket except Ryan's own check; tests cover unset, global, per-repo, hc missing, over limit; a scratch window with a stub hc shows the indicator; `scripts/gate.sh` passes.

## Parallel work
Other builds are running on the same base: desktop notifications (docket-platform, new-item detection, config) and one sibling below. Keep edits to shared files (navigation tables, config parsing, skill text, catalog help) minimal and additive; expect to merge main before close-out. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. The boundary test crates/docket-platform/tests/boundary.rs is pinned by checksum: do not change it; if you believe you must, stop and ask the coordinator.

## Skills
tdd at the existing seams; verify-before-claiming; code-review (Standards, Spec) against the base.

## Report back
What changed, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.30.4/evidence/ in the main checkout (before/after pairs cropped to what changed, one full window, stub data only, a caption each). Scratch windows on workspace 15 silent, closed and verified. Then send the report path.
