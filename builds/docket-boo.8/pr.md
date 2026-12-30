## Summary

Another machine's tab gets Home beside Board: that machine's lanes, epics and Landed for the selected project, read only, in its own start order (your pick B: status strip under the tabs).

```text
another machine's tab
  tabs           Home · Board · List · Graph · Triage · Timeline · Backlog
  Home           Building · Finishing up · On deck (with that machine's #1, #2) · Blocked
                 Epics and other work · Landed; no build or edit controls
  status strip   one reader_status shared with Triage
                   Home: what to do beside the warning, wrapping below when narrow
                   Triage: detail kept at the right, as approved in #676
                   both: the last read's age beside the warning
  out of contact the last Home page stays, with its age
  older docket   Home says to update it; the other tabs still work
  Decisions      keeps its controls when open beside Home

machines
  read: home     its own versioned read and cache; filtering to one project keeps the machine-wide queue numbers
```

Tickets: docket-boo.8
Design: docket-boo.8 docket-q-d14b7214f3e65500 daeefefdfb0642dcb40d034e543fd1a125865099bb469677c8d40ecdf81783b8 B: status strip under the tabs
Visual change: docket-boo.8/remote-home: another machine's tab shows its Home for the selected project, in that machine's start order
Visual change: docket-boo.8/offline: out of contact, Home keeps the last page and shows its age in the strip
Visual change: docket-boo.8/older-docket: an older docket on that machine gets an update message on Home only
Visual change: docket-boo.8/other-tabs: Board, List, Graph, Triage, Timeline and Backlog still work next to Home

## Try it

After install, open another machine's tab, select a project and click **Home** beside **Board**. Compare it with Home on that machine: the same builds, reviews and #1/#2. Switch to **Triage** to see its machine-wide order and the notice kept at the right.

## Evidence

Captured: 07b68c1bba5553df33788516dbf77e7d015d267b 724933c39489636a009784e0699d225a93152e5c

Both sides come from regular builds in a private Sway session at 1600 × 1000, light theme, with a made-up boathouse machine, Harbor and Workshop projects, an isolated Herdr peer and a stub forge. Main has no Home on that tab, so the before pictures show Board.

| Change | Before | After |
| --- | --- | --- |
| docket-boo.8/remote-home | ![before](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/remote-home/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/remote-home/build-after.png?raw=true) |
| docket-boo.8/offline | ![before](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/offline/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/offline/build-after.png?raw=true) |
| docket-boo.8/older-docket | ![before](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/older-docket/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/older-docket/build-after.png?raw=true) |
| docket-boo.8/other-tabs | ![before](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/other-tabs/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/other-tabs/build-after.png?raw=true) |

Other states, after: that machine's own Home for comparison ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/extras/build-local-home.png?raw=true), Triage with its notice at the right ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/extras/build-triage.png?raw=true), the older-docket message wrapping at a narrow width ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/extras/build-narrow.png?raw=true), approving from Decisions beside Home ![after](https://github.com/rpmessner/docket/blob/b54692f8463093f89252a552cf1b4f6405fbd677/docket-boo.8/extras/build-approved.png?raw=true)

- Compared remote Home with the scratch peer's own Home: the same build, review and #1/#2 queue. An integration test checks that filtering to one project keeps the machine-wide numbers.
- Checked a first failed read, repeated Home-only failures while the connection stayed up, keyboard input and reconnect. The Home body differs by zero pixels between online and offline.
- Main read the new peer, and the branch opened an older peer's Board, List, Graph, Triage, Timeline and Backlog. Approving from Decisions saved a Go mark on the older peer. A real GitHub approval was not tried; the forge was a stub.
- 68 machine-window tests, both versioned reads and the scoped slot-order test pass. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, and `docket check` passed.

## Merge Danger

**Door:** two-way

**Blast Radius:** machines

Adds a new versioned read between machines; an older docket ignores it and keeps its other tabs. Shares `reader_status` with Triage from #676. docket-8xg.6, building now, removes Timeline from this tab.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
