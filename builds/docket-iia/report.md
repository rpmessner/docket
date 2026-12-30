Proposed one kanban flow in `docs/specs/flow.md` (`6e112d97`, `feat/docket-iia-plain-flow`). Every new ticket starts in Backlog. The proposal removes Go, pauses, and holds as separate states, while keeping exact-commit merge approval visible in Blocked when required. It lists five follow-up builds; none were filed.

To review, read the column table, then walk the three cases under “Moving over.” The main policy change to check is that a dependency clears at Done, not at merge when a required release remains.

`docket check` passed with 40 unrelated ticket warnings. Both unstaged and staged `git diff --check` passed. A source comparison covered all 14 pickup values, seven shown states, and nine hold kinds plus the machine wait. No code or UI changed; no Rust gate ran. The proposal awaits owner acceptance.
