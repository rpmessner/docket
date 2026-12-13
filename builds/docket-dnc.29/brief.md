# Brief: docket-dnc.29 — Window: count badges for questions waiting

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-badges on feat/docket-dnc.29-question-badges. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.29 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.29/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.29 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.29/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: e090cde9a75facd578698a24c84be07e7dc60496 (branch feat/docket-dnc.26-open-evidence: main plus answer feedback, Timeline, notice fix and evidence opening).

## Goal
Ryan: "a little circled number in the corner of the tabs for things that have open questions, like a hint to let you know that a non-active window is asking you questions". Repo buttons in the top bar and the Questions button in the bottom bar carry a small circled count of questions waiting on him.

## Read first
AGENTS.md (including Scratch windows: workspace 15, silent, close and verify); `docket show docket-dnc.29`; docs/specs/docket.md and docket.design.md (Questions, what "waiting on you" counts, the top bar, the existing question badges on board cards); crates/docket-window: view.rs (bars), model.rs and watch.rs (which repos are loaded and watched), questions.rs (the heading count).

## Decisions already made
- One counting function, shared with the "Waiting on you · N" heading, so badge and heading can never disagree. Counted per repo.
- Every configured repo's questions are counted and watched, not only the selected repo's: check what the model loads for non-selected repos today and extend the watch if needed, off the UI thread, without re-reading tickets for repos not on screen.
- Look: a small filled circle at the top-right corner of the button, overlapping its edge, accent colour with the background colour for the digit, from Theme only. 1 to 9, then 9+. Nothing at zero. It must not change the button's size or shift the bar. While a card is in Receipt/Leaving the badge changes at the same moment as the heading count.
- `docket ui state` reports the per-repo counts so agents and tests can read them. No sound, no desktop notification, no Herdr call in this slice (report how a Herdr-side hint could be done as glue, per decision 22b; do not build it).
- Another build (docket-dnc.28) is changing the Timeline's idle values at the same time: stay out of the timeline and ages modules. No new dependency. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Skills
tdd at the counting function and through GPUI dispatch (ask in a non-selected scratch repo, badge appears; answer, badge goes); verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Tests as above pass; `scripts/gate.sh` passes; captures of a scratch window with two scratch repos (one with 3 waiting, one with 12) are in builds/docket-dnc.29/evidence/; no scratch window left open (state the check). Never ask or answer questions in Ryan's real repos.

## Report back
What changed, evidence paths, review findings, commit SHAs, gate tail, a `## Try it` block. Then send the report path.
