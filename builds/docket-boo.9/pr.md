## Summary

Home is the first tab and the Board is gone, here and on another machine's tab; Graph keeps its epic filters in an Epic status menu (your pick B: filter menu).

```text
tabs (this window)          Home · List · Graph · Triage · Backlog        (Board removed)
tabs (another machine's)    Home · List · Graph · Triage · Backlog        (Board removed; Home read only)
saved Board tab             opens Home
docket ui send board        opens Home (agents' alias kept)
footer "1 stuck"            opens Home at the top, scope kept
Graph                       Epic status: All · Active · Cross-blocked · Idle · Finished (menu, with a checkmark)
Home first draw             from the window's own snapshot; Landed extras read in the background
```

Tickets: docket-boo.9
Design: docket-boo.9 docket-q-0b82a24250ac7460 1534d152314085a8881ab85ab31490a191e06d64e839018bdd80c84cd6fccd23 B: filter menu
Visual change: docket-boo.9/local-tabs: Home is the first tab and the Board is gone
Visual change: docket-boo.9/remote-tabs: another machine's tab drops the Board and keeps read-only Home
Visual change: docket-boo.9/stuck-count: the footer's stuck count opens Home at the top
Visual change: docket-boo.9/graph-filter: Graph's epic filter is an Epic status menu
Visual change: docket-boo.9/graph-applied: with Cross-blocked chosen, the menu shows the choice and Graph shows only those epics

## Try it

After install, open docket: Home comes up first and there is no Board. Click the stuck count in the footer: Home opens at the top. On Graph, open Epic status and pick Cross-blocked.

## Evidence

Captured: 0ddc08a461cb2481cebf904759532d6debf44149 4e0266708b3a2a9a59c963ad409524d689e6002b

Both sides come from regular builds in a private Sway session at 1600 × 1000, dark theme, with made-up Harbor tickets, isolated Herdr and a stub forge.

| Change | Before | After |
| --- | --- | --- |
| docket-boo.9/local-tabs | ![before](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/local-tabs/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/local-tabs/build-after.png?raw=true) |
| docket-boo.9/remote-tabs | ![before](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/remote-tabs/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/remote-tabs/build-after.png?raw=true) |
| docket-boo.9/stuck-count | ![before](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/stuck-count/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/stuck-count/build-after.png?raw=true) |
| docket-boo.9/graph-filter | ![before](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/graph-filter/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/graph-filter/build-after.png?raw=true) |
| docket-boo.9/graph-applied | ![before](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/graph-applied/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/graph-applied/build-after.png?raw=true) |

Known gap, after: with Herdr and the forge unreachable, the unchanged notices fill Home on a warm switch ![after](https://github.com/rpmessner/docket/blob/ac844a6a00662fdfb0aa3bbff949070beef788b5/docket-boo.9/extras/build-warm-outage.png?raw=true). docket-boo.16 folds them into one line.

**Check 9, accepted by the owner in docket-q-78b3cef9e7cf256d.** Paired release medians in ms; 3 cold starts and 6 warm switches each.

| Case | Build | Cold control | Warm control | Cold first rows | Warm first rows |
| --- | --- | ---: | ---: | ---: | ---: |
| Normal | Board | 1,806.26 | 39.06 | 1,777.13 | 91.31 |
| Normal | Home | 1,809.76 | 36.70 | 1,856.59 | 97.74 |
| Outage | Board | 1,548.60 | 28.24 | 1,683.57 | 86.22 |
| Outage | Home | 1,589.27 | 34.30 | 1,603.27 in 1 of 3 | none in 6 of 6 |

- **Check 1:** for 103 open tickets in eight frozen projects, the state and reason in Home (93 rows), List (103), Graph (63 with a node), Triage (103), Backlog (10) and the ticket reader (82) match the read-only command at one timestamp, with no differences. The test uses the data each view draws from, not screenshots.
- In the private window: a saved local Board opened Home with All projects and the saved Decisions tab; a saved remote Board opened read-only Home; Enter and Space on the stuck count kept the scope; the `board` alias and all five Epic status choices worked in both scopes; an older peer without Home data showed the update notice.
- The workspace suite passed 2,796 tests (1,236 window tests). The no-desktop build, `cargo deny`, lint floor, platform boundary, text guard and 116 Python script tests passed, and `docket check` reported no errors.
- **Not passing yet: lint.** `scripts/gate.sh` stops at Clippy on this machine's new Rust 1.101 with the same findings on main and on this branch, none in this change; docket-cc1 fixes main's.

## Merge Danger

**Door:** one-way

**Blast Radius:** window

The Board, its epic map, filters and lanes are deleted with no way back; ticket data is unchanged. docket-boo.16 (Home's outage warning) builds on this.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
