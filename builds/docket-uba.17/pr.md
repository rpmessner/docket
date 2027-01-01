## Summary

Puts the window frame design the owner approved on 2026-12-30 into main, with its tickets, so the children of docket-uba.17 can build from it.

```text
docs/specs/
├── window-frame.md         # the approved design: one sidebar, one header, one drawer on every tab
└── window-frame/           # six mockup pictures (made-up data)
tickets/
├── docket-uba.17.md        # One frame around Board, List and Graph
└── docket-uba.17.1-.9.md   # header, sidebar, epic menu, drawer, chat move,
                            # Ready starts right away, delete build limits,
                            # clear old update schedules, delete check-ins
```

Tickets: docket-uba.17

All ten tickets stay in Backlog. The owner moves the children to Ready.

## Evidence

No code changes, so there is nothing to run. The design page renders on GitHub with its pictures. `docket check` passes on the branch (it ran in the commit hook).

The pictures are mockups with made-up data, not captures of a real window.

## Merge Danger

**Door:** two-way

Adds docs and ticket files only.

**Blast Radius:** none

🤖 Generated with [Claude Code](https://claude.com/claude-code)
