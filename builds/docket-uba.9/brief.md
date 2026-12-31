# Builder guide

You have one ticket. Read it, then decide how to do the work. This page replaces the older builder rules.

## Rules

1. Build only what the ticket asks. If something else needs doing, mention it when you finish.
2. Work only in your own worktree and branch. Stop only programs you started, by their process ID. Never touch another session's terminal or files.
3. If you need a decision from the owner, send it to your coordinator with `hc send <coordinator> "[<ticket> question] …"`, with your recommendation. The coordinator puts it on the docket board. Carry on with anything the answer can't change.
4. If the change is visible and the ticket has no approved picture or wording, make pictures and ask before you build it.
5. Commit your work. Don't push, open a pull request, merge or change ticket status.
6. If a guard refuses a command, don't work around it. Use the form it suggests or tell the coordinator.

## How to work

Your choice. Test what you change, and reproduce a bug before you fix it. Review your own diff, and use a skill, a second reader or a recording only when the work calls for it.

Run the tests for what you changed. Don't run the full checks: they run once, just before the merge. Run one heavy command at a time under `nice -n 19`, using at most a quarter of the processor cores.

## When you finish

Write a few lines to `builds/<ticket>/report.md` in the main checkout: what changed, what you tested, how to try it, and anything unfinished or uncertain. Link pictures of a visible change.

Send `[<ticket> report] <path>` to the coordinator and end your turn. You'll be woken if the full checks fail or the owner wants a change.

## This build

**Ticket:** docket-uba.9, "The graph shows what is holding up what" (feature). Read it with `docket show docket-uba.9` from the main checkout `~/dev/utils/docket`, including instruction 17ec638c1692.
**Branch / worktree:** `feat/docket-uba.9-graph` at `~/dev/utils/docket-worktrees/docket-uba.9-graph`. It starts from docket-uba.7's unmerged commit aadc6789 (board Home and the automatic move, on main 56536123), not from main.
**Report:** `~/dev/utils/docket/builds/docket-uba.9/report.md`.

**The design is settled.** Owner chat walked the owner through it and they said yes, so file no design question. Build exactly what "The graph" section of `~/dev/utils/docket/docs/specs/idea-to-done.md` describes, matching its two pictures:
- `~/dev/utils/docket/docs/specs/idea-to-done/graph.png`;
- `~/dev/utils/docket/docs/specs/idea-to-done/graph-picked.png`.

Read those files from the main checkout: they aren't on your branch yet. The graph shows only what is holding up what, with the same cards, words and colours as the board:
- Unlinked cards aren't drawn. They're counted in the bottom bar, whose link opens the board.
- "holds up N" counts every open card further along the chain.
- Picking a card, by mouse or keyboard, lights its whole chain and fades the rest.
- Switching between Board and Graph keeps the project and epic.
- Dragging and zooming still work with many linked cards.

**Delete:** the epic map, the arrows between epics, the row of counters and the symbol key, with the code only they use.
**Leave alone:** the board, List, ticket links, and dragging and zooming.

**Running sibling:** docket-uba.7 (t10j7) keeps working on its own branch. It's porting hold-based owner steps and deleting the old flow, so it will touch shared window and core files. When it sends new commits, I'll tell you to merge them. Keep your changes to the graph and what only it uses, so the merge stays small.

**Pictures (Specified):** compare the running window with the two design pictures, and say where they differ. Use made-up harbor data in a scratch `XDG_DATA_HOME` and a scratch project copy. Never capture the owner's real window or data. Capture these from the same normal build and data, at 972×595 and 1642×685:
- before (aadc6789) and after (your head): the Graph page;
- after only: the graph with a card picked.

Name them `before-<size>-graph.png`, `after-<size>-graph.png` and `after-<size>-picked.png` in `builds/docket-uba.9/evidence/`.

**Done when:**
- a window test fails first and then passes for each of:
  - unlinked cards not drawn and counted in the bottom bar;
  - holds-up counting the whole chain;
  - picking lighting the chain, by mouse and keyboard;
  - Board↔Graph keeping project and epic;
- `rg` finds no epic-map, counter-row or symbol-key code left;
- fmt, clippy with warnings denied, and the docket-window tests pass with an empty private `XDG_DATA_HOME`.

The full `scripts/gate.sh` runs after docket-uba.7's final commit is merged in. List every command and its result in the report.

