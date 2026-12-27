# Home: ticket plan

For the approved spec `docs/specs/home.md` (docket-q-db6e47c0565b684f) and its design pack. 14 tickets: 13 in docket, one in skills.

They go under a new epic, "Home: what's building, on deck and blocked", in Backlog. They do not go under the planning ticket docket-aub, because that has your Go and they would inherit it.

"Pictures first" means you pick from pictures of that screen before it is built. Layout B is the starting point.

## Part one: one state for every ticket

| # | Ticket | What it delivers | Waits for |
| --- | --- | --- | --- |
| 1 | One state for every ticket, as a command | A read-only command lists every ticket in one project or all of them with its state, reason and time, from tickets, holds, builds and clocks. It records nothing. Also times how fast the Board opens today, to compare later. (Decisions 1, 2, 3 except rows 7 to 11, 4, 6, 7, 33) | docket-075, now being built |
| 2 | Pull requests and the start order in the ticket state | Approved work stops saying "Review the pull request" and shows how long ago you approved it. On deck uses docket's real order. `docket stalled` prints the Stuck tickets, and its data for tools stays the same. Includes the four pull requests of 26 December as a test. (3 rows 7 to 11, 5, 8, 14) | 1 |
| 3 | What each blocked ticket really waits for | The command groups blocked tickets by the end of the chain, across projects, each counted once, with things waiting for you first. (16 to 20) | 1 |
| 4 | The same words in List, Graph, Timeline and the open ticket | Building, Finishing up, On deck, Blocked, Stuck, Done and "Needs your approval" everywhere, with one mark each. The footer says "N stuck". The Board keeps its lanes until it goes. Closes docket-aig, which asked what "stalled" means. Pictures first. (1, 2, 34 except where it opens, 37) | 2, 3 |

## Part two: Home

| # | Ticket | What it delivers | Waits for |
| --- | --- | --- | --- |
| 5 | Home's lanes: stuck, building, finishing, on deck, blocked | The top of the page for one project and all projects, at every window size, with every message in the spec's "What the page says" table that belongs to it. You can open it to try it; the Board stays the first tab for now. Pictures first. (10 to 20, 30, 31) | 2, 3 |
| 6 | Epics, other work and Landed on Home | One line per epic with its menu, every standalone ticket by name, and Today and Yesterday. Pictures first. (22 to 26, 29) | 5 |
| 7 | One epic on Home | Click an epic for the same lanes with only its tickets, and go back to the same place. Graph stays on the same epic, and "Start coordinator" still works. Pictures first. (27) | 6 |
| 8 | Home on another machine's tab | Home from that machine's own records, its last page when out of contact, and a clear message when its docket is too old. Pictures first. (32) | 6 |
| 9 | Home replaces the Board | Home becomes the first tab, and the Board, its epic map, filters and lanes are removed. Graph keeps the epic filters. The footer count and the agents' `board` command open Home. Speed is compared with ticket 1's timing. README updated. (9, 28, 33, 34, 37) | 4, 7, 8 |

## Part three: added facts

| # | Ticket | What it delivers | Waits for |
| --- | --- | --- | --- |
| 10 | Time in stage and fix round on cards | Both are read from build records and shown on cards; records without them show nothing. Pictures first. (35) | 9 |
| 11 | Dispatch records when a test pass starts (skills) | A line when a test pass starts, next to the result line it already writes. Older docket versions ignore it. (35) | nothing |
| 12 | "Tests running" on Home | Shown from that line until the result; no result after 45 minutes shows as Stuck. Pictures first. (3 rows 6 and 13, 35, 36) | 10, 11 |
| 13 | A hold can wait for a machine | Holds can name a machine, and Home lists them under dates and machines. Old holds keep their text under "Other reasons". (16, 21) | 9 |
| 14 | One working day with Home | Compares every open ticket's state across all views on the live projects. Then you use Home for a day and say whether it answers "are we stalled, and on what?" without asking in chat. (Checks 1 and 11) | 9, 12 |

## When you can use it

- After 2: a command, which I can use to answer "are we stalled?" from one place.
- After 4: every view uses the same words.
- After 5: you can open Home beside the Board.
- After 9: Home is the first tab.

## Order and overlap

- 2 and 3 can be built side by side, and so can 4 and 5, and 7 and 8, unless docket finds they edit the same files.
- 11 can start at any time.
- docket-q9m.4 also changes `docket stalled`. Whichever lands second fits in with the first; neither waits.
- docket-n0r.5 (project settings screen) edits the same window but not the Board.

## Checks covered

1: tickets 4, 9, 14. 2: 3. 3: 2. 4: 2. 5: 2, 5, 6. 6: 1, 12. 7: 1, 5. 8: 5. 9: 1, 9. 10: 1. 11: 14.
