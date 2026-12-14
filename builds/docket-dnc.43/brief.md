# Brief: docket-dnc.43 — Coordinator roles: one required global coordinator, separate repo coordinators

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-roles on feat/docket-dnc.43-coordinator-roles. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.43 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.43/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.43 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.43/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- Never run the real launcher and never focus or label a real terminal: it moves the owner's screen and changes his sessions. Use a recording launcher and a recording Herdr in tests, as the existing coordinator tests do.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.

## Goal
Docket knows two coordinator roles that can never be the same session, the window never hands the owner the global coordinator when he asked for a repo's, and a missing global coordinator is visible and startable. The ticket (in this worktree, uncommitted: commit it first) is the scope.

## The owner's words and decision
"I shouldn't launch a coordinator from the docket window and surprise it's the global one not the docket-specific one; maybe we should require a global one and then we can launch individual project coordinators; it feels a bit confused." He then chose (question docket-q-69d22792ff7ebddb, 2026-12-14): the proposed model, and "for an uncovered repo the global one only merges pull requests you approved and tells you the repo has no coordinator".

## Read first
AGENTS.md; the ticket; docs/specs/docket.md decisions 35 and 37; `crates/docket-core/src/coordinator.rs` and `coordinator/link.rs` (the link machine: states Offline, Connected, Global, Choose, Trouble, None, Ended, EndedGlobal, Starting, Focusing; a repo coordinator is a terminal labelled role=coordinator whose folder is in the repo; the global one is today an address in config, `coordinator = "…"`, plus a `[coordinators]` table of per-repo addresses); the status line and Go tab code that renders these states; `docket coordinator --json`.

## Decisions already made
- Roles as types. Global coordinator: a terminal labelled `role=global-coordinator`; exactly one is valid; it owns no repo. Repo coordinator: a terminal labelled `role=coordinator` whose folder is inside the repo; none or one per repo. A terminal with both labels, or a global-labelled terminal inside a configured repo acting as that repo's coordinator, is refused with a plain message naming the terminal: the type that represents an observed coordinator must not be able to hold both.
- Two machines, not one with more states: the per-repo link machine, and one global machine for the whole window (Offline, Present, Missing, Several, Ended, Starting, Focusing, with Start, Resume, Fresh, Focus as in the repo machine). Declare both with `docket_fsm::machine!`. The repo machine's states become: Offline, Own (was Connected), Covered (no repo coordinator, a global one present; was Global), Uncovered (no repo coordinator and no global one; was None), Choose, Trouble, Ended, Starting, Focusing. EndedGlobal leaves the repo machine: it belongs to the global machine.
- Start from a repo always launches that repo's coordinator, in Covered and Uncovered alike, and the launcher is asked for the repo role explicitly. There is no path on which Start or Focus on a repo's status line returns or focuses the global coordinator. In Covered the status line reads "No coordinator for <repo> · covered by global <address>" with "Start coordinator" as its one action; focusing the global one happens only from the global control.
- The global control lives in one place that is not a repo's status line (recommendation: the window's top bar beside the project picker area, visible in every repo): "Global coordinator: <address>" with Focus; "No global coordinator" with Start; ended with Resume and Start a new one, same wording family as decision 37. Missing is a warning state, not an error: repo coordinators keep working.
- Routing: a repo's notices go to its own coordinator; with none, to the global one, and the notice says the repo has no coordinator. With neither, the existing "not delivered" receipts apply. Docket only routes and labels; what the global coordinator is allowed to do with a notice is skill text in another repo, not code here.
- Launcher contract (the `coordinator-start` command belongs to another repo; do not edit it, write to the contract below and list it in the report so its owner can match it): repo start `coordinator-start --focus REPO` as today; global start `coordinator-start --global --focus`; focus-only `coordinator-start --focus --expect ADDRESS REPO` for a repo and `coordinator-start --global --focus --expect ADDRESS` for the global one; `--fresh` as today; replies `global: focused ADDRESS`, `global: resumed OLD at NEW` with the same two-line hang-up form as the repo replies. Until the launcher supports `--global`, a failed global start must read as a plain one-line message, not a crash.
- Config: `coordinator = "<address>"` and the `[coordinators]` table are read for one more release as a fallback only when no terminal carries the matching label, each with a one-line notice in `docket check` and the window saying the setting is deprecated and what replaces it. Agents never edit the owner's config: write the migration as an owner step in the report (label his sessions, then delete the lines), do not perform it.
- `docket coordinator --json` keeps its per-repo map and adds the global record; `source` gains values that tell own, covered and config fallback apart. Say exactly what changes; other repos' scripts read this.
- The docket repo itself gets no special case: with no repo coordinator it is Covered like any other.
- Captures of the status line in Own, Covered, Uncovered and Ended, and of the global control in Present, Missing and Ended, at 658 and 1198 logical pixels with made-up data; ux-critique: one main action per place, and the two roles never look alike.
- Three sibling builds are changing the window at the same time (a "N stalled" count on the status line and a Stalled group on the Go tab; Pull requests moving into the decision pane; an epic map on the Graph). Keep status line edits small and expect a merge there.
- Protected, do not change: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.
- Spec decision (use number 43; the coordinator renumbers at integration if needed), amending 35 and 37 where they say otherwise, and README.

## Ask first
Any change to a launcher reply docket already parses; removing the config fallback; anything that would relabel a terminal without the owner's click.

## Skills
principles (state-machine-skeleton; illegal states unrepresentable); tdd at both machines and the observation that feeds them; ui-patterns; ux-critique; verify-before-claiming; code-review against the base: Standards, Spec, Risk (public JSON, launcher contract, shared config).

## Done when
Every acceptance box holds with evidence; rendered tests with real clicks and a recording launcher cover: Start in Covered and Uncovered launching the repo role, no path focusing the global one from a repo, global Missing then Start, global Ended then Resume and Fresh, two global labels, both labels on one terminal, config fallback with its notice, routing with and without each role; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): both machine tables, the launcher contract as built, the `docket coordinator --json` change, the owner's migration step, captures, tests, commit SHAs, gate tail, a Try it block. Then send the path.
