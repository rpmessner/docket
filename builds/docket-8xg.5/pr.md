## Summary

Another machine's tab gets its own read-only Triage: that machine's First, In turn and Paused (your pick B: read-only reader).

```text
another machine's tab
  tabs           Board · List · Graph · Triage · Timeline · Backlog   (Timeline stays)
  status strip   under the tabs: Read only · Not connected + "Last read 14s ago" beside it · Triage needs a newer docket
  columns        First · In turn · Paused, as that machine shows them; no drag, no buttons
  footer         select a card to read what it waits for and holds up
  older docket   only Triage says so; Board, List, Graph, Timeline and Backlog still work
  out of contact the last complete page stays, with its age

machines
  Overview       optional "triage" capability, so older dockets keep working
  read: triage   its own versioned read and cache; shares docket-core's Triage model with this machine
```

Tickets: docket-8xg.5
Design: docket-8xg.5 docket-q-467102f482e99109 4049a35c11470a2f00b0df5b467c798d7c5f0fb3ced12e69d9afbbac0bcbcf47 B: read-only reader
Visual change: docket-8xg.5/read-only: another machine's tab shows its own First, In turn and Paused, with no controls to change them
Visual change: docket-8xg.5/too-old: Triage says that machine needs a newer docket
Visual change: docket-8xg.5/offline: the last page stays, with how long ago it was read beside the warning
Visual change: docket-8xg.5/other-tabs: a machine too old for Triage still shows its other tabs

## Try it

After install, open another machine's tab, then **Triage** (under **Tickets** in a narrow window). Compare the three columns with Triage on that machine. Select a paused card to see what it holds up. Disconnect the machine after a read: the cards stay and **Last read** ages.

## Evidence

Captured: a0befca764428c2082591e0491d6fe0584148962 c8def8403c974558e5949555f65e74d406a120f4

Both sides come from regular builds in a private Sway session at 1600 × 1000, light theme, with a made-up Boathouse machine and Harbor project, isolated Herdr and forge fixtures. The other machine ran the real docket command line. Main has no Triage on that tab, so the before pictures show Timeline and List.

| Change | Before | After |
| --- | --- | --- |
| docket-8xg.5/read-only | ![before](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/read-only/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/read-only/build-after.png?raw=true) |
| docket-8xg.5/too-old | ![before](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/too-old/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/too-old/build-after.png?raw=true) |
| docket-8xg.5/offline | ![before](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/offline/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/offline/build-after.png?raw=true) |
| docket-8xg.5/other-tabs | ![before](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/other-tabs/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/other-tabs/build-after.png?raw=true) |

Other states, after: a selected paused card ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/extras/build-after-selected.png?raw=true), the same machine's own Triage for comparison ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/extras/build-peer-local-triage.png?raw=true), a partial read ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/extras/build-after-partial.png?raw=true), never read ![after](https://github.com/rpmessner/docket/blob/d5105810cd654ba003c7910ad1d37458b774549c/docket-8xg.5/extras/build-edge-never-read.png?raw=true)

- Compared the other machine's own Triage with this reader; mouse, keyboard and drag attempts did not change its saved First order or pauses.
- An older docket's Board, List, Graph, Backlog, Timeline and decision tabs all worked. A partial read kept the last complete page.
- A rendered test for the footer's "Waits for" row failed on the repeated words and passes now.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, including 20 Triage window tests, and `docket check` passed.

## Merge Danger

**Door:** two-way

**Blast Radius:** machines

Adds an optional capability and a new versioned read between machines; an older docket ignores it and keeps its other tabs. The status strip (`reader_status`) is shared, and docket-boo.8 (Home on another machine's tab) reuses it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
