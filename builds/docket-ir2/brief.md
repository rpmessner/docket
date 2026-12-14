# Brief: docket-ir2 — Onboarding a repo that is not in the owner's config has no working path

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-onboard on feat/docket-ir2-onboard-repo. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-ir2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-ir2/report.md, not inside this worktree. Then run `hc send t1 "[docket-ir2 report] /home/rpmessner/dev/utils/docket/builds/docket-ir2/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 5aa1ac3c8ddcdd617575dfb928bc3506a788f770 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read or write the owner's real config or reach the real hc. For any PTY probe set SHELL=/bin/sh: a default shell resets XDG_CONFIG_HOME.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.

## Goal
A coordinator can bring a repo to docket and the owner can accept it from the window, without anyone hand-writing a config file. The ticket (in this worktree, uncommitted: commit it first) is the scope and records what went wrong on 2026-12-13.

## What happened
The we_go_next_dev coordinator onboarded its repo. `docket init` refused because tickets/ already existed, so it hand-wrote docket.toml. It then filed a question asking the owner to add the repo to his config; `question new` accepted it, but the window shows only configured repos, so the owner never saw it and asked why the repo was missing. The owner then asked why he must edit a file by hand to say yes. Agents are not allowed to edit his config (a safety hook refuses it), and that stays.

## Read first
AGENTS.md; docs/specs/docket.md (config: repos, watch, coordinators; who may write what; the owner role; the repo row in the window; watch-only repos from docket-iwj as the nearest precedent for a repo that is shown with less than full function); `docket init`; how the window loads and reloads config; README "Configure".

## Decisions already made
- Design first, as the opening section of your report and before window code: where an add request is recorded and how the window finds it, as a state table (Requested, Added, Declined, Withdrawn). Constraints:
  - The request must be visible without the repo being in the owner's config, and must not let an agent make the window read an arbitrary path silently: the owner sees the path and what adding it means before anything from that repo is loaded.
  - Prefer a small record in the owner's data area (XDG data home, beside pull approvals) written by `docket repo request` run inside the checkout; an agent may write a request, only the owner's Add writes config.
  - Add writes the repo into `repos` in the owner's config, preserving the file's other content and comments, atomically. Decline records that and stops the request reappearing; the owner can add by hand later.
- Window: a pending request shows in the repo row as a distinct, non-selected entry (use ux-critique on two placements at 658 and 1198 and choose); activating it shows the path, the ticket prefix, how many tickets, who asked, and Add or Decline. After Add the repo appears without a restart. Verify whether config changes are already picked up live; if not, make them so for this path and say what else is not.
- `docket init --adopt`: for a checkout with tickets/ and no docket.toml. Prefix from the ids present; refuse on mixed prefixes or none; never rewrite ticket files; print what to do next (check, then repo request).
- Half state: with tickets/ and no docket.toml every command gives the same one-line instruction, or works. No command errors differently from the others.
- Warning: commands that depend on the window (question new, step create, hold, and notices) print one stderr line when the repo is not in the owner's config, naming `docket repo request`. They still succeed.
- `docket --skill` gets a short onboarding section. The tickets skill belongs to the skills coordinator: report wording, do not edit.
- Another build (docket-do0) is fixing check --all for legacy folders: leave check's document rules alone.
- Rendered tests with real clicks for Add and Decline in a scratch window with separate XDG config, data and runtime dirs; captures at 658 and 1198: request pending, the detail with Add, the repo present after Add.
- No lint or protected file changes. Spec decisions and README.

## Skills
principles (state-machine-skeleton); tdd; ui-patterns; ux-critique on rendered captures; verify-before-claiming; code-review against the base: Standards, Spec, Risk (this writes the owner's config: prove an agent path cannot reach the write, and that a malformed or hostile request file cannot make the window load a repo).

## Done when
Every acceptance box holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the design and state table, the placement chosen and why, captures, tests, what an agent can and cannot do, commit SHAs, gate tail, a Try it block. Then send the path.
