# Brief: docket-dnc.24 (slice 2) — Triage screen: the timeline

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-timeline on feat/docket-dnc.24-timeline. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.24 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report-r3.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.24 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report-r3.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 670a0338e8bf130593131104e226415c9a6329a3 (branch chore/remove-interim-view).

## Goal
Ryan picked design A for triaging tickets by age and staleness: a timeline of created, last note and last change (question docket-q-64c48439978f6059; he chose it over the recommended queue). Build it into the window as a new screen.

## Read first
AGENTS.md; `docket show docket-dnc.24`; /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report.md (the design session: definitions, production notes, the three decisions it left open) and evidence/A.html with its screenshot (open the HTML source; do not launch a browser on Ryan's desktop); builds/docket-dnc.24/report-r2.md (`docket ages`, already on main: Repository::ages gives every fact you need); docs/specs/docket.md and docket.design.md (screens, navigation skeleton, colours, decision 22b); crates/docket-window (how Board, Graph and Questions hang off the navigation state machine; graph.rs for pan/zoom and hit testing).

## Decisions already made (coordinator's; record any you change and why)
- A fourth screen, "Timeline", in the bottom bar after Questions, per repo like the others; `docket ui send timeline` and `docket ui state` cover it; the interaction log records it. Add it to the navigation table, not as a side flag.
- Follow A.html's layout and encodings as the accepted design; where the mock-up and the live theme disagree, the theme (Omarchy colours via Theme) wins. One row per non-closed ticket, longest idle first; a time axis with marks for created, last note, last commit and status-since; the idle stretch from last change to today drawn so that long idle rows stand out; today's line; single-commit imports distinguishable (commits == 1).
- Facts come only from Repository::ages; no thresholds stored anywhere. Read ages off the UI thread or cached per snapshot so the screen stays responsive (dotfiles: about 20 ms, 84 tickets); refresh with the existing watch.
- Clicking a row opens the existing ticket drawer. No triage actions (close, defer, still wanted) in this slice: report how you would add them.
- Axis range: from the oldest created to today, with wheel zoom and drag pan on the time axis using the graph's click-versus-drag rule (4 px). Keep it simple if that is too much: fixed range first, report the rest.
- Three other builds are touching docket-window now (answer feedback in questions/, evidence opening in cards.rs/drawer.rs, a notice bug in core): put the screen in its own module and keep edits to shared files (navigation table, bottom bar, state, catalog/help, skill.txt) minimal and additive. No new dependency without asking. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Test data and windows
Scratch window with isolated XDG_RUNTIME_DIR and XDG_STATE_HOME (docket only; WAYLAND_DISPLAY as an absolute path to the real socket). Never drive or close Ryan's window (check `docket ui state` pid). Reading ~/dev/dotfiles tickets for a realistic picture is fine, read only; keep its ticket text out of anything committed (docket is public).

## Skills
tdd at the pure layout function (facts → rows and x positions) and through GPUI dispatch for navigation and row click; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Tests cover layout (ordering, nulls for tickets without history, single-commit imports, one-day-old repos), navigation and row click; `scripts/gate.sh` passes; captures of the scratch window on docket's own tickets are in builds/docket-dnc.24/evidence/, compared by eye with A's screenshot, differences listed.

## Report back
What changed, differences from the mock-up, evidence paths, review findings, commit SHAs, gate tail, a `## Try it` block. Then send the report path.
