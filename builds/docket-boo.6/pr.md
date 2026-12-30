## Summary

Below the lanes, Home gains **Epics and other work** and **Landed** (your pick A: work table, stacked days).

```text
Home
  lanes          Building · Finishing up · On deck · Blocked  (unchanged)
  Epics and other work   per project, in your project order
    epic row     name → · Closed n/m · What's happening · ⋯ (Backlog, Close epic)
                 epic also in a lane:  Epic ticket: <its lane state>
                                       Child work:  <building / held / waiting for…>
    nested epic  indented under its parent
    Not in an epic   one line per ticket with its state and reason
  Landed         Today above Yesterday, count + latest five Git closures, Show N more
  empty          each section says why it has no rows
```

**One departure from your picked picture:** option A showed one line per epic. An epic that also sits in a lane now takes two lines: **Epic ticket** (the same state as its lane card) and **Child work** (what its tickets are doing). Without the split, the On deck lane said "Not in line yet" while the table said "Held" for the same epic. In the pictures this applies to Tide station rollout, Pier sensor checks and Ferry status boards; every other row keeps one line.

Tickets: docket-boo.6
Design: docket-boo.6 docket-q-ab3ed9dca22daab0 9db7ae6968daecfe562f46cb4a098b52da0fdce595e0f86e63bf674032dffd61 A: work table, stacked days
Visual change: docket-boo.6/epic-progress: one row per epic with its closed count, activity and main blocker; nested epics under their parent; epics in a lane split Epic ticket from Child work
Visual change: docket-boo.6/other-work: every open ticket outside an epic gets its own line with its state and reason
Visual change: docket-boo.6/epic-actions: the shared ⋯ opens the existing Backlog and Close epic confirmations from Home
Visual change: docket-boo.6/landed: Today above Yesterday, each with a count, up to five tickets and Show more; no times
Visual change: docket-boo.6/empty-sections: Work and Landed each say why there are no rows

## Try it

After install, open Home (`docket ui send home`), choose All projects and scroll below the lanes. Compare an epic in On deck with its **Epic ticket** line. Expand Blocked's "5 held" and match it with the **Child work** and standalone rows. Open a finished epic's ⋯, choose Close epic, and cancel. In Landed, choose Show more on a day with more than five tickets.

## Evidence

Captured: 57b6eaf58054de4c4b24e371c99c32762b642eb3 0b8da7c77641133c1223afabf4692f40643f9746

Both sides come from regular builds in a private Sway session at 1600 × 1320, light theme, with made-up Harbor, Atlas and Quiet projects, isolated Herdr and a stub forge.

| Change | Before | After |
| --- | --- | --- |
| docket-boo.6/epic-progress | ![before](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/epic-progress/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/epic-progress/build-after.png?raw=true) |
| docket-boo.6/other-work | ![before](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/other-work/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/other-work/build-after.png?raw=true) |
| docket-boo.6/epic-actions | ![before](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/epic-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/epic-actions/build-after.png?raw=true) |
| docket-boo.6/landed | ![before](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/landed/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/landed/build-after.png?raw=true) |
| docket-boo.6/empty-sections | ![before](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/empty-sections/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/empty-sections/build-after.png?raw=true) |

Other states, after: Blocked's five held tickets expanded ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/extras/build-five-held-proofs.png?raw=true), Today expanded ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/extras/build-landed-expanded-proofs.png?raw=true), Close epic from Home ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/extras/build-epic-close-after.png?raw=true), one project ![after](https://github.com/rpmessner/docket/blob/ba9dda6c0227888cfa8cf1208fe338b9733b0e96/docket-boo.6/extras/build-one-project-after.png?raw=true)

- A rendered test puts the same epic in a lane and in the table and compares them; it failed before the fix and passes now. It also expands Blocked and checks five distinct tickets.
- In the private session, the stub forge reported a merge while the ticket stayed open: Home showed "Merged, not closed" in Finishing up. Closing and committing the ticket moved it to the top of Today. No live GitHub merge was made; merge detection reads the forge's 50 most recent outcomes.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, and `docket check` passed.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

New Home sections reading the shared ticket-state decision; no ticket data changes. docket-euh.8 (#673) touches nearby window code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
