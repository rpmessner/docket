# Brief: docket-dnc.25 — Questions: show that an answer landed and the list moved

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-answered on feat/docket-dnc.25-answer-feedback. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.25 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.25/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.25 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.25/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: e561acdaeb1d1b64b48a8a3db687b9bc90b1f4aa (branch chore/remove-interim-view, which holds the ticket).

## Goal
Ryan, after answering his first question in the window: "we need some kind of animation or better telegraphing that a question is going away and another one is springing to the top when you answer one; it's a little *too* quick and seamless it almost seems like nothing's changed". After this build, answering (or Not now, or asking for more evidence) is unmistakable: he sees what was recorded, sees the card leave, and sees the list move.

## Read first
AGENTS.md; `docket show docket-dnc.25`; docs/specs/docket.md (Questions decisions, state table) and docket.design.md; crates/docket-window (the Questions screen, its FSM use, model/watch); builds/docket-dnc.10/report.md.

## Decisions already made (coordinator's design; record any you change and why)
- Sequence on a recorded answer: (1) the card stays in place and turns into a receipt for about 1.2 s: its controls are replaced by one line such as "Accepted" / "Answered: <first words>" / "Set aside" / "Asked for more evidence", in the ready colour with a tick; (2) the card then collapses (height and opacity) over about 200 ms while the cards below slide up; (3) the heading count changes at the moment of collapse and briefly highlights. No toast layer, no sound.
- The answer file is written at step 1, immediately; the animation never delays or gates the write. A failed write shows the error on the card and nothing leaves.
- Model this as explicit states on the existing skeleton (state-machine rule in AGENTS.md / spec): e.g. Open → Receipt → Leaving → Gone, with timer events; a file change arriving mid-animation (the watcher re-reading the store) must not make the card vanish early or reappear. Several cards may be mid-exit at once.
- Reduced motion: if GPUI/the platform exposes a reduced-motion preference use it; otherwise honour an env var DOCKET_REDUCED_MOTION=1: receipt shown, no collapse animation.
- `docket ui send answer …` (agents/tests) goes through the same path; `docket ui state` reports a card in Receipt/Leaving so tests need no sleeps on wall-clock guesses. The interaction log records the answer once.
- Use GPUI 0.3's own animation facilities; probe the API in the vendored source before designing around it. No new dependency without asking. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Test data and windows
Never answer a real question: the questions under /home/rpmessner/dev/utils/docket/questions are Ryan's. Work in a scratch repo with its own questions, in a scratch window started with isolated XDG_RUNTIME_DIR and XDG_STATE_HOME (for docket only; pass WAYLAND_DISPLAY as an absolute path to the real socket). Do not drive or close Ryan's window (check `docket ui state` pid first).

## Skills
tdd at the state-step seam and through GPUI dispatch as existing window tests do; verify-before-claiming; code-review (Standards, Spec) on your diff against the base.

## Done when
Tests cover the state steps, the mid-animation store refresh, two overlapping exits, a failed write and reduced motion; `scripts/gate.sh` passes; captures of a scratch window at receipt, mid-collapse and after are in builds/docket-dnc.25/evidence/.

## Report back
What changed, the states table, evidence paths, what a still capture cannot show, review findings, commit SHAs, gate tail, and a `## Try it` block: exact commands for a scratch repo with three questions so Ryan can answer them in a scratch window without touching real ones. Then send the report path.
