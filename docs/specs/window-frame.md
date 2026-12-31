# One frame around Board, List and Graph

The window keeps the same shape on every tab. Only the middle changes.

**Status:** approved by the owner on 2026-12-30. Tickets are under docket-uba.17, in Backlog.

## The whole thing

```text
┌───────────────┬─────────────────────────────┬──────────────┐
│ Needs you   3 │ Board  List  Graph   Epic ▾ │ drawer       │
├───────────────┼─────────────────────────────┤ opens over   │
│ All projects  │                             │ the view,    │
│ docket      2 │                             │ closed until │
│ skills      1 │  the board, list or graph   │ you open     │
│ dotfiles      │                             │ something    │
│ foreman       │                             │              │
│               │                             │              │
│ Projects  ▾   │                             │              │
└───────────────┴─────────────────────────────┴──────────────┘
```

We take one part at a time: Needs you and the drawer, the sidebar, the epic filter, the header, the bottom bar.

## Why

Board arrived with its own slim header. List and Graph kept the old one: project tabs on top, boxed tabs below, a Review desk always open on the right and a bar along the bottom. The window changes shape when you switch tabs.

## Decided

| Decision | Whose | When |
|---|---|---|
| Board, List and Graph share one header design. | Owner | Dec 30 |
| Needs you and the project tabs become a sidebar, with the Projects menu at the bottom of it. | Owner | Dec 30 |
| The epic filter is redesigned and works on all three tabs. | Owner | Dec 30 |
| The drawer that Board has today is the one place for documents and anything you'd otherwise answer in a popup, on every tab. | Owner | Dec 30 |
| Layout A: a sidebar with full project names, and the epic filter as a menu in the header, beside the tabs. The menu has a search box, and each epic shows its progress. *Not chosen: epics listed in the sidebar; a slim sidebar with epics in a row of buttons.* | Owner, from three clickable mockups | Dec 30 |
| The bottom bar goes away on every tab. | Owner | Dec 30 |
| Chat is a button on each project in the Projects menu, next to Pin. | Owner | Dec 30 |
| Build limits go away entirely. What is in Ready is what gets built: you control how much runs by what you move there. | Owner: "that can just be metered by what's in a 'go' lane" | Dec 30 |
| Machine check-ins go away completely, with the code behind them. | Owner | Dec 30 |
| Automatic docket updates on other machines go away too. A machine gets a new docket when its dotfiles sync runs. | Owner | Dec 30 |

![Layout A: Board with the epic menu open](window-frame/board-epic-menu.png)

![Layout A: List with an epic picked and a pull request in the drawer](window-frame/list-drawer.png)

## Approved with the final mockup

Proposed by the chat, shown in the final mockup and approved by the owner on Dec 30.

- **Projects menu:** opens upward from the bottom of the sidebar. Each project has Settings, Pin and Chat. The sidebar lists pinned projects, any project that needs you, and the one you are in.
- **Drawer:** closed until you open something, and it covers the right side of the view instead of squeezing it. One thing shows at a time. Opening something from inside it adds a Back step; Close returns you to the view as you left it. Project settings open here.
- **Small menus** (the epic filter, status, a card's ⋯) still open next to what you clicked.
- **Pictures** open full size over the whole window. Close or Esc returns to the drawer.
- **Narrow window:** the sidebar folds into one button at the left of the header, showing the project and how many things need you. Clicking it opens the sidebar over the view.
- **Epic filter:** stays picked when you switch tabs; changing project clears it. Finished epics sit behind one line at the bottom. On Graph it replaces the Epic status menu and the "1 of 6" arrows.
- **Header:** tools only one tab needs sit at the right end: search and status on List, zoom on Graph.
- **No limits:** every Ready ticket starts as soon as foreman sees it. A ticket blocked by another still waits for it. Two tickets that touch the same files both start, and any clash is sorted out at merge.
- **Building count:** the sidebar shows how many builds are running, with no limit beside it.

![Projects menu open](window-frame/projects-menu.png)

![Graph with a ticket and its picture in the drawer](window-frame/graph-ticket.png)

![Narrow window with the sidebar opened over the board](window-frame/narrow-sidebar.png)

![Narrow window with project settings in the drawer](window-frame/narrow-settings.png)

## How we will know it works

1. Switching between Board, List and Graph moves nothing except the middle and the tools at the right end of the header.
2. An epic picked on one tab is still picked on the other two.
3. Needs you, a ticket, a pull request, a document and project settings all open in the same drawer on all three tabs, and Back retraces each step.
4. Chat in the Projects menu opens that project's chat, or starts it if there is none.
5. With several unrelated tickets in Ready, foreman starts all of them, and nothing in docket asks for or shows a limit.
6. No check-in, sign-up or automatic update command, screen or schedule is left, and docket still installs through the dotfiles sync.

## Order

1. The frame: sidebar, shared header, epic filter, drawer. The bottom bar goes last, once Chat has moved.
2. Build limits, in docket and foreman together, so foreman never waits for a slot that no longer exists.
3. Check-ins and automatic updates. Machines that signed up need their schedule removed before the code goes.

## Not part of this

- The graph's own redesign, which is already agreed in [From idea to done](idea-to-done.md#the-graph).
- What a ticket shows when you open it.
