## Summary

This PR proposes one plain kanban flow, written up in `docs/specs/flow.md`. Every ticket sits in exactly one column you can see, and that column is the whole truth. There are no Go decisions, pauses or holds behind it, and every new ticket starts in Backlog. Nothing changes until the owner accepts the flow and the build tickets.

```mermaid
flowchart LR
    Backlog -->|scheduled| Ready
    Backlog -->|scheduled, blocker known| Blocked
    Ready -->|picked up| InProgress[In progress]
    InProgress -->|ready to finish| Review
    InProgress -->|no finishing work| Done
    Review -->|fixes| InProgress
    Review -->|close-out complete| Done
    Ready & InProgress & Review -->|next action can't proceed| Blocked
    Blocked -->|last blocker clears| Ready
    Done -->|reopen| Backlog
```

What the proposal settles:

- **Columns and moves:** six columns, and who or what moves a card out of each one.
- **Epics:** an epic groups tickets. It doesn't carry decisions, and its children don't inherit Go or pauses.
- **Settings:** build limits, design and review steps, and merge rules still govern the work. They never add columns or require Go.
- **What exists today:** each piece is mapped to a column, a card badge, a setting, or removal. That covers Go (direct and inherited), pauses, all hold kinds plus the machine wait, blockers, questions, steps, pull requests, the slot queue, First, priority, project order, the 14 pickup values and the 7 shown states.
- **Moving over:** how existing tickets would map to the new columns, plus three cases to try.
- **Build tickets:** five, listed but not filed.

The main policy change to check is that a dependency clears at Done, not at merge when a required release remains. That replaces Project settings decision 28.

Tickets: docket-iia

## Evidence

A written decision only: no code and nothing visible changes, so there is nothing to try or picture.

- A comparison against the source covered all 14 pickup values, the 7 shown states, and the hold kinds plus the machine wait.
- `docket check` passed (existing ticket warnings only). `git diff --check` passed.

## Merge Danger

**Door:** two-way. A proposal document; building it needs the owner's acceptance and the five build tickets.

**Blast Radius:** none until accepted. Accepting it would replace Go marks, pauses, holds as a state and inherited epic approval, and change Home, Triage and Backlog.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
