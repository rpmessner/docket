# Triage: ticket plan

For the approved spec `docs/specs/triage.md` (docket-q-31b764eee673995b) and its design pack. Seven tickets, all in docket.

They go under a new epic, "Triage: choose what goes first, and pause the rest", in Backlog. They do not go under the planning ticket docket-g4i, because that has your Go and they would inherit it.

"Pictures first" means you pick from pictures of that screen before it is built. Layout B is the starting point. Numbers in brackets are the spec's decisions.

| # | Ticket | What it delivers | Waits for |
| --- | --- | --- | --- |
| 1 | Pause an epic or ticket without losing its approval | Pause and Resume on a ticket's own page and as an owner-only command. Works on blocked work and whole epics, can end by itself, and lets begun builds finish, fix rounds included. Agents and coordinators see what is paused and until when. Pictures first. (7 to 11, 13, 18, 21, 24, 25) | docket-boo.3 |
| 2 | Put work first in the start order | Do first, Not first and the order, on a ticket's own page and as an owner-only command. Free slots follow the list and what it waits for, and each project keeps its one slot. Has its own formal check of the slot order. Pictures first. (1 to 6, 24) | 1 |
| 3 | The Triage page | The three columns, the top two reasons on each First card, and the strip showing what the selected card waits for and holds up. Every action works by button and keyboard, with Undo. Opens beside Timeline so you can try it. Pictures first. (12, 14 to 21) | 2, docket-boo.3 |
| 4 | Drag cards, and open an epic to its tickets | Drag between columns and up and down the First list. Open an epic to put one of its tickets first or pause it. Pictures first. (19) | 3 |
| 5 | Triage on another machine's tab | That machine's own columns and reasons, to read only. Pictures first. (23) | 3 |
| 6 | Triage replaces Timeline | Timeline goes. Move to Backlog and Close as stale move to the strip's menu, and the README is updated. (22) | 4, 5 |
| 7 | Turn the paused code moves into real pauses | After you say yes on a card, the 28 code moves become pauses until fm-0v5.13 is done, and the stand-in blockers are removed. (26) | 1 |

## Order

Ticket 1 waits for the first three Home tickets, as you agreed. Only the page (3) truly needs them. Tickets 1 and 2 could start before Home.

## One change to Home

docket-boo.4 updates the words in List, Graph, Timeline and the open ticket. Timeline is going, so that ticket leaves Timeline alone. If Home reaches you first, Timeline keeps its old words until ticket 6 removes it.

## Checks from the spec

| Check | Ticket |
| --- | --- |
| 1, 2: the list sets the next slot, and each project keeps one | 2 |
| 3, 4: pausing an epic, and a pause that ends by itself | 1 |
| 5: the warning, and "You paused this" | 3 |
| 6: agents are refused | 1 and 2 |
| 7: speed with 150 tickets | 3 |
