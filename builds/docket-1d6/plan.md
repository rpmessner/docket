# Clearer controls: ticket plan

For the approved spec `docs/specs/controls.md` (docket-q-5d7ea5343b7721c1) and its design pack. Six tickets, all in docket.

They go under a new epic, "Controls that look like what they do", in Backlog. They do not go under the planning ticket docket-1d6, because that has your Go and they would inherit it.

"Pictures first" means you see that screen in pictures before it is built. What you already picked is the starting point, so the pictures are mostly for screens the mockup doesn't show. Numbers in brackets are the spec's decisions.

| # | Ticket | What it delivers | Waits for |
| --- | --- | --- | --- |
| 1 | The new look for buttons, dropdowns and tabs | The shared controls change once, and every screen that uses them follows: raised buttons, dropdowns with no box, tabs joined to their page, sunken choices, quiet icons. Pictures first, for List, Graph, project settings and results. (1 to 3, 6 to 8, 17, 18, 20) | nothing |
| 2 | Links and folds stop looking like buttons | History, All decisions, Results, Back and Open on GitHub become links with arrows. Hide tickets becomes an arrow on the heading. Adds the test that stops a screen drawing its own controls. Pictures first. (4, 5) | 1 |
| 3 | One button and a menu in Backlog and Work approvals | The "⋯" menu, with mouse and keyboard, and the first two lists that use it. Starts with a list of every action in the window today, so none gets lost. Pictures first. (9 to 12, 19) | 1 |
| 4 | One button and a menu in the Review desk | Questions, pull requests, your steps and results. Chat becomes an icon, and Send answer appears once you type. Pictures first. (the table, 14, 16) | 3 |
| 5 | Approve is a plain button on a ticket's own page | The Approval dropdown goes, and its actions move to the button and "⋯". Pictures first. (the table, 15) | 3 |
| 6 | The same on another machine's tab, and a last check | That machine's cards follow the same table. Then every screen is checked in greyscale and against ticket 3's list of actions, and you use it for a normal day. Pictures first. (22, all checks) | 2, 4, 5 |

## How this fits with Home and Triage

- Neither waits for these tickets, and these don't wait for them. Whichever comes second uses what is there.
- Home's and Triage's pages use the shared controls, so ticket 1 restyles them wherever they are by then.
- docket-8xg.1 (Pause) and docket-8xg.2 (Do first) say their buttons go "beside Approval" on a ticket's page. I change that to match what you approved: Do first is the button once a ticket is approved, and Pause is behind "⋯". If they are built before ticket 5, they put both beside Approval for now, and ticket 5 moves them.
- Board and Timeline get only what comes through the shared controls.

## Checks from the spec

| Check | Ticket |
| --- | --- |
| 1: greyscale | 1, and all screens in 6 |
| 2: one filled button per pane, one button with words per row | 3, 4, 5 |
| 3: no action lost | list made in 3, checked in 4, 5 and 6 |
| 4: Approve still takes one click | 3 |
| 5, 6: nothing moves, and contrast | 1 |
| 7: no screen draws its own | 2 |
| 8: a normal day | 6 |
