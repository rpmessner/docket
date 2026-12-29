# One status vocabulary (docket-xg4.16, docket-xg4.24)

The [Home spec](home.md) replaces this vocabulary. The rules below describe the previous window.

## Goal

Use the same five words, order and marks in ticket views: Blocked, Ready, Building, Stalled, Done. Do not show raw ticket-file status. Pull request words stay separate. Backlog is a place, not a sixth state. Epics show progress and are Blocked only when all open children are blocked.

## Stalled and coordinator handoff (docket-xg4.44)

On the local Board, List and footer, Stalled means work fell out of the normal process and needs attention. Being stopped is not enough. These three surfaces share one rule and the same Stalled membership within a project scope, before any extra List filters.

| Evidence, in precedence order | Display |
| --- | --- |
| Closed ticket | Done |
| Unreadable hold or question | Blocked, with “Hold unreadable” or “Question unreadable” |
| Gate not responding | Stalled, with the observed reason |
| Running normally | Building |
| Registered wait (such as a hold, owner ask, open pull request, slot or design wait) | Its normal placement, never Stalled |
| Herdr attention or error, usage limit | Stalled, with the observed reason |
| Coordinator's review or publish stage, or a current report awaiting review from the matching build round | Coordinator handoff, not Stalled |
| Confirmed absent build on a claim, or ended turn without a normal wait or handoff | Stalled |
| No reliable live observation | Keep the ordinary ticket projection; don't infer a stall |

Use the scheduler's current line and unexpired grants, not its estimated capacity, to decide whether a claim is waiting for a slot. A prepared claim can wait normally for any job kind. A build that started, freed its slot and disappeared without rejoining has no such wait.

The Board puts normal handoffs on a shelf below the lanes, headed “Coordinator handoff (N)”. Its cards say “Waiting for review” or “Waiting to publish”. The List uses the same labels without adding a handoff filter; the Stalled filter excludes handoffs. A List filtered only to Stalled says “No stalled tickets.” when empty. An empty shelf, Stalled lane or zero footer chip is hidden.

The rule reads evidence; it does not change how claims, build stages or holds are recorded. CLI diagnostics, the remote summary contract, Graph, Timeline and the reader are outside this change.

## Checks

- With the thirteen-ticket design fixture, the Board lane and filtered List contain exactly `harbor-01` through `harbor-04`, and the chip says “4 stalled”. The shelf shows six handoffs; two cards remain in Building.
- An unreadable hold or question shows Blocked with the matching warning on both Board and List; neither contributes to Stalled.
- Use the owner-approved pictures for 1198 dark and 658 light. Check the shelf can still be reached by scrolling a crowded Board.
