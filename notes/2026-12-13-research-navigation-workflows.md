# What the owner does beside Herdr

| Job | Frequency in this sample | Today’s path and friction |
|---|---|---|
| Check one project or scan all | 70 actual changes, 55 in decision views | Read badges → click repo, repeat. View stays, drawer clears. Four repos already produce runs of switches; twenty buttons won't fit. No combined queue. |
| Answer a question | 15 Accept, 5 Choose, 1 refused Write; 3 evidence inspections | Repo → Questions → read card → answer in place. Evidence adds a drawer. Moving on to another repo can hide the receipt. |
| Approve a proposed merge | 18 approval records across 9 processes; 23 labelled clicks, only 2 PR drawer picks | Repo → Pull requests → Approve on row; optionally open description first. Don't force a detail step. Assent in docket, **not** a GitHub review or merge. |
| See what is stuck | 15 Graph visits, 28 node toggles, 25 drag ends, 73 zoom records; Timeline 4 visits, 1 pick | Board → Graph → pick a dependency, or Timeline → inspect longest idle. Board has no blocked-only cut. Gestures aren't separate investigations. |
| Find a ticket by words | Unknown; 15 Board picks, not search queries | Scan epic rows → card → drawer. Timeline orders open work by idleness, not words or priority. No plain searchable list. |
| Review closed work | Unknown; explicit epic complaint | Board → Done → most recent three per active row. `+N more` is text, finished epics summarized. No next click. |
| Steer the queue | No Go/Ungo events; limit edits not distinguishable here | Ticket → drawer → Go; Builds → global/repo + or −. Ready isn't authorization, and authorization doesn't launch a build. Keep both controls near work. |

**Protect four paths:** (1) scan across projects without losing the current view, (2) answer from evidence and move to the next decision, (3) approve straight from a row and see the receipt, (4) find and inspect any ticket, including old Done or blocked work. The fourth is an explicit unmet need, not inferred demand from clicks.

## Reading the trace

1,631 rows in `events.jsonl`, no `.1`, 13 Dec 2026 06:32:33–20:26:15 UTC. One owner, less than one day, multiple changing builds. No reliable human/test attribution. Use process lifetime as session, not attention time. Of 23 PIDs, 17 had interaction under this definition. Actual clicked repo changes per active PID in first-seen order: **3, 0, 1, 5, 5, 0, 5, 0, 24, 6, 4, 1, 1, 1, 4, 3, 7** (median 3). Seven more Switch clicks reselected the same repo. Changes by screen: Board 11, Graph 3, Questions 17, Timeline 1, Pull requests 38.

Start a visit at first click, scroll, zoom, drag end, approval or interactive navigation; split on repo or primary screen change. Keep drawers/documents with their origin. Use the 23 window Switch initializations and 43 `send` navigations for context only; break runs on sends, don't credit their actions. A click can precede navigation and already carry the destination repo. Compare Switch to prior navigation, not the click. No transition across a process boundary.

| Screen | Visits | With action | Bounce | Next Board | Graph | Questions | Timeline | Pull requests |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Board |25|4 (16%)|21|–|6|5|0|6|
| Graph |15|5 (33%)|10|4|–|4|0|2|
| Questions |36|13 (36%)|23|1|4|–|1|7|
| Timeline |4|1 (25%)|3|0|0|2|–|0|
| Pull requests |55|25 (45%)|30|1|2|7|1|–|

53 screen changes, excluding same-screen switches. Action means at least one pick, node toggle, graph manipulation, evidence inspection, response attempt, approval click/record, PR link, new-ticket click or refresh before leaving or trace end. Bounce means none: a glance, scroll or launch en route can succeed. On the narrower outcome measure 13 question visits included an answer attempt and 17 PR visits included recorded approval. Clicks and records are different signals; don't subtract them to count failures.

### Repetition and possible dead ends

- Keeping only changed repos, screen commands, picks, response attempts and approval records: switch → Questions → answer 6 times; switch → Pull requests → approval 4; answer → Pull requests → approval 4; approval → switch → approval 4. Intermediate reading/clicks may occur. No notification event or typed text: can't attribute an arrival to a notice or reconstruct a query.
- Collapsing consecutive identical screens, overlapping returns: PR → Questions → PR 5, reverse 3; Graph → Board → Graph 3; Graph → Questions → Graph 2, reverse 1; Questions → Timeline → Questions 1; PR → Graph → PR 1. Could be comparison, not confusion.
- 40 clicks with no hit (PR 20, Questions 14, Board 4, Graph 2). No coordinates on those clicks to prove any targeted `+N more`. The dead end is established by `graph/dashboard.rs` (`RECENT = 3`) and `board.rs` rendering the note without an action, not by assigning intent to misses.
