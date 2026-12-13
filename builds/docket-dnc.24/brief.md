# Brief: docket-dnc.24 — design mock-ups: triage tickets by age and staleness

## Standing rules
- You are a design session. Your coordinator is the Claude Code session in Herdr terminal t1. Ryan is asleep: decide design choices yourself and record them; list open decisions in the report.
- Work only in /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/evidence/ (an untracked folder in the main docket checkout; write nothing else in that checkout, run no git commands that change it). Start no child agents. No commits, no push.
- Do not create, edit or close tickets. Never run foreman service verbs. Never stop or restart herdr-core or quit Herdr. Never run hc with XDG_RUNTIME_DIR changed. Do not send anything to the open docket window (no `docket ui send`); `docket ui state` and `docket ui shot <file>` are allowed, to see the current look.
- Use /usr/bin/rm, not rm. The docket repo is public but this evidence folder is untracked: real ticket titles from private repos may appear in files here, and nowhere else.
- Report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report.md, then `hc send t1 "[docket-dnc.24 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report.md"`.

## Goal
Ryan wants "a way to visually triage by date/staleness" in the docket window: spot tickets that are old, untouched, or probably out of date, and deal with them quickly. Produce mock-ups he can open in a browser in the morning and react to, with a recommendation.

## Read first
Load the skills `prototype` (UI branch), `ui-patterns`, `ux-laws`, `ux-critique` and `dataviz`. Read docs/specs/docket.md decisions 22a (board), 22b, 25 and docs/specs/docket.design.md; crates/docket-window/src/theme.rs and board.rs for the real colours, type sizes and card shape; take `docket ui shot` pictures of the Board and Graph to match the look. Earlier accepted mock-up for reference of fidelity: builds/docket-dnc.18/evidence/board-mockup.html.

## Data
Real data, computed by you into one JSON file in the evidence folder: for each open ticket in ~/dev/dotfiles, ~/dev/utils/skills and ~/dev/utils/docket (read with `foreman ls --json` in dotfiles and skills, `docket ls --json` in docket; read only): id, title, type, priority, status, parent, blocked_by, created, last touched (date of the last git commit that changed the ticket file: `git log -1 --format=%cs -- tickets/<id>.md`), date of the last note in the body if any, days in current status if derivable from git history, and whether it is ready. Most docket tickets are two days old, so dotfiles gives the real spread (October to December). State today's date as 2026-12-13.

## Produce
1. Three clearly different directions, each a self-contained HTML file using the window's real colours and card style, driven by the JSON (inline it so the file opens by double-click):
   - A: time as position (for example a timeline or swim lanes by age bucket: this week, this month, older, with epics as rows).
   - B: staleness as heat on the existing Board (cards keep their column; age shown by a quiet visual channel such as a fading edge or an age chip; sort and filter by untouched-for).
   - C: a triage queue (one stale ticket at a time or a dense sortable list, oldest untouched first, with the three actions close as stale, defer, still wanted shown as buttons that only update the mock-up's own state).
   You may replace one of these with a better idea; say why.
2. A switcher page (index.html) linking the three, with one paragraph each on what it is good and bad at.
3. Define "stale" precisely for each direction (which dates, which thresholds, how blocked or deferred tickets are treated so they do not all look rotten) and say what docket would have to compute.
4. Run `ux-critique` on each rendered variant (screenshot them with a headless browser if one is available: chromium --headless --screenshot; otherwise critique from the markup) and fix what the mock-up can fix.
5. Using the real data, write the actual triage list this produces for dotfiles: which open tickets look stale and why. That is useful to Ryan by itself.

## Report back
The file paths to open, your recommendation and why, the definition of stale, the triage list, open decisions for Ryan worded so that "yes" accepts your recommendation. Then send the report path.
