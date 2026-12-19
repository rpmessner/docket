# docket-dnc.37.6 · Design pass

Graph loses cross-epic blockers first: it lays out siblings only. Board runs out of height: all 14 open rows survive Blocked only. In Harbor, 13 of 20 unmarked ready tickets sit in idle epics. Folding them without counts would hide most of the queue.

Open `builds/docket-dnc.37.6/evidence/` in the main checkout:

- `concept-a.html` · Stack. Six priority rows, two folded groups, full-width detail. **Recommend A**, plus C's named neighbour label.
- `concept-b.html` · Index. Fast switching, but at 1024 px the rail clips the third node column.
- `concept-c.html` · Map. Compare epic tiles, then focus on one and its blockers. Returning to the map costs a click.

Try Ready · 20 unmarked, 2 cross-epic links, Finished → Quick export, and Mark 20 go → Confirm → Undo. Switch Graph/Board inside Offline maps. All data is local and made up. The folder has 39 PNGs. Headless Chromium verified the queue, blocker view, finished list, counts and bulk undo. No scratch window remains.

`notes/2026-12-13-research-graph-at-scale.md` committed as `0631ab2` on `design/docket-dnc.37.6-graph-at-scale`. `docket check` passed. No product changes. The trace shows 12 Graph Go clicks in one process, not how often Ryan would mark a project or trade width for faster switching. Native layout with dense fan-in and live refresh remains untested.
