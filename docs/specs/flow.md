# One board, one column per ticket

Proposal for docket-iia. Nothing changes until the owner accepts the flow and the build tickets.

Every new ticket starts in **Backlog**, including epics and tickets filed from chat. Home shows every ticket once in the selected scope, including Done. All views and commands read the same saved column.

## What moves a card

| Column | What you know | What moves it next |
| --- | --- | --- |
| Backlog | Nobody will pick it up. | The owner or coordinator schedules it into Ready. If a known blocker prevents the next action, scheduling puts it in Blocked and names the blocker. |
| Ready | The next action can be picked up. | Docket assigns it when a worker and any needed slot are available. The coordinator or Foreman records actual pickup into In progress for planning, design, building, or fixes, or into Review for finishing work. |
| In progress | Someone owns the work. | The worker hands it to Review when it's ready to finish, or closes it as Done if there is no finishing work. |
| Review | The work is in review, checks, publication, merge, or release. | The worker sends it back to In progress for fixes if it can start them, or to Ready to queue them. Docket records Done when close-out is complete. |
| Blocked | The next action can't proceed. The card names what must change and who or what can clear it. | When the last blocker clears, Docket puts it in Ready. The coordinator records clearance when Docket can't verify it. Nobody has to approve pickup again. |
| Done | Work is closed. | The owner or coordinator can reopen it into Backlog. |

Ready is the work list. Scheduling needs no approval or receipt. Answering a question never schedules a Backlog card.

When the next action can't proceed, Docket records the wait and the move to Blocked together. A question only blocks if work needs its answer. A required merge approval puts the card in Blocked with a link to the pull request. When approval covers the current commit and no blocker remains, Docket moves the card to Ready for merge pickup. If a new commit invalidates approval, Docket moves it back to Blocked. The merge guard still checks the exact commit.

The owner or coordinator can put work aside in Backlog, or close it without delivery in Done with a reason. A running worker must hand off or acknowledge Stop first. A failed run that needs intervention goes to Blocked with a recovery action. An overdue but still runnable action gets a badge, not a new column.

A move records its cause and actor. The card shows the next action, links, queue place, and elapsed time. Docket shows missing worker or forge data without moving the card or authorizing a start or merge.

## Epics group tickets, not decisions

An epic has its own card and needs no build slot. The owner or coordinator picks it up from Ready and closes it once its children are Done. Its badge counts direct children done. Moving an epic leaves its children where they are, and moving a child leaves the epic where it is.

Children and standalone tickets share the same columns. A child's epic badge opens the same board filtered to the epic's descendants. Bulk moves list the exact cards before saving and don't affect future tickets.

## Settings control the work, not the columns

- Machine and project build limits control when Ready work that needs a slot can start. Keep each project's guaranteed slot and the collision checks. Release a slot when the worker stops to wait. A continuation that needs a worker slot queues for one again. No project can add columns, schedule newly filed tickets, or require Go.
- Settings decide which design, review, Try it, check, and pre-publish steps run, and who picks the design. A required pick, failed check, or owner action that stops work moves the card to Blocked. A skipped step never counts as a pass.
- Risk, branch, and merge rules still decide whether a pull request may merge. Settings that require approval do so for the merge, not for the ticket. Keep the existing protections for unreadable rules and protected changes.
- Required install or release work keeps the ticket in Review after merge, or Blocked if a release can't proceed. Done means close-out is complete: merge and any required install or verified release, or completion of work that doesn't need a merge. A ticket dependency clears at Done. This replaces the early unblock after merge in [Project settings, decision 28](project-settings.md#after-the-merge).
- Notices and cleanup do not move cards. Foreman and the coordinator report the same events to Docket. A Foreman reconnect or repeat event doesn't move a card twice or start a second run.

## Where today's controls go

Home becomes the board, with Backlog as a column and Triage actions on the cards. This replaces the ticket flow in [Home](home.md), [Triage](triage.md), [Project settings](project-settings.md), and [Docket and foreman](foreman.md).

| Today | In this flow |
| --- | --- |
| `open`, `in_progress`, deferred `backlog`, `closed` | Replace with the saved column. Deferred tickets go to Backlog; closed tickets go to Done. |
| Direct and inherited Go, including Go from chat | Remove. No inherited permission, Work approvals list, or Undo wait before pickup. Undoing a board move is a move, not a timer. |
| Direct and inherited pauses, including pause-until | Remove. Use Backlog to put work aside. If another ticket really must finish first, use a dependency and show Blocked when the work is scheduled. |
| Hold: `Owner`, `Ask`, `Pull` | Remove the hold. Put a real wait in Blocked and show the owner action, question or step, or exact pull request on the card. Answers and approvals keep their own records. |
| Hold: `Instruction`, `Rescope`, `Ticket` | Remove the hold. Show the instruction or scope decision on a Blocked card, or make `Ticket` a normal dependency. |
| Hold: `Condition`, `Until` | Blocked with the condition (auth, quota, or harness) or deadline. A reminder alone doesn't block. |
| Hold: `ParkedRepo` | Remove project parking. Put work aside in Backlog, or use a dependency if it needs a ticket in another project. |
| Machine wait (`Machine` in `pickup.rs`, counted as `Rescope` among the nine hold kinds) | Blocked with the named machine and the event that clears the wait. |
| Blockers | Keep dependency links on the card. A dependency moves scheduled work to Blocked when it stops the next action. The last blocker clearing moves Blocked to Ready, never Backlog to Ready. |
| Design pick, questions, steps, pull requests | Keep the records and card links. An unresolved requirement belongs in Blocked. Informational asks and a pull request with no pending requirement don't block work. |
| Slot queue and grant | Ready badges show queue place and Starting. A grant does not start a card. A failed launch that needs intervention goes to Blocked with the reason; a retry that needs no intervention stays Ready. A real file collision goes to Blocked and names the other ticket. |
| First list, priority 0 to 4, project order | Remove First and its inherited rank for epics and blockers. Keep priority as a card badge. Within available capacity, continuing builds go first, then priority (0 first), then project order and oldest ticket first. Project order is a setting, not a column. |

Retire the two state projections in [`pickup.rs`](../../crates/docket-core/src/pickup.rs) and [`ticket_state.rs`](../../crates/docket-core/src/ticket_state.rs).

| Old names | Where they go |
| --- | --- |
| Pickup: `Building`, `Map` | In progress after pickup. Planning has a work type badge, not a separate queue or slot. |
| Pickup: `TurnEnded`, `InReview` | Review after a handoff, or Blocked if finishing work can't proceed. |
| Pickup: `BuildBlocked`, `BuildError`, `Held`, `NeedsDesign`, `WaitingOnYou` | Blocked with the real reason when progress stops. A mere late check is an overdue badge. |
| Pickup: `WaitingForSlot`, `Granted`, `Unclaimed` | Ready and its queue badges for scheduled work. Unscheduled work stays in Backlog. |
| Pickup: `Paused`, `WaitingForUndo` | Remove both values. Paused work goes to Backlog at cutover; new chat requests start there like other tickets. |
| Shown: `Done`, `Building`, `FinishingUp`, `OnDeck`, `Blocked` | Done, In progress, Review, Ready, and Blocked, respectively. |
| Shown: `Stuck`, `NeedsApproval` | No columns for these. Use Blocked for a real stop, or an overdue badge on the current column. Work waiting only for Go goes to Backlog. |

## Moving over

Preview one column for every ticket before switching. Keep closed and deferred work where it belongs. Preserve live work and unfinished pull requests in their working or waiting columns, even without Go. Of the rest, put paused, parked, or unscheduled work in Backlog. Put scheduled work with a real wait in Blocked and the rest in Ready. Use existing Go only to propose which work was scheduled. The owner resolves uncertain cases before starts resume. Preserve open asks and merge receipts. Only one system can start work during the switch.

Try a new child ticket, a standalone ticket, and a visual fix with a required merge approval. Each starts in Backlog. Schedule the first behind a dependency, let the second queue for a slot, and take the fix through a new commit after approval. At each stop, check that the card appears once and names the action that can move it.

## Build tickets after acceptance

1. **Save one column per ticket.** Define the moves, preview the old-to-new mapping, and give every reader the same saved answer.
2. **Make Home the board.** Show each card once, with epic filters, reasons, queue badges, and the controls now in Triage and Backlog.
3. **Drive starts and waits from the board.** Make Foreman and the coordinator move cards on pickup, waits, retries, and handoff without changing slot protections.
4. **Use project rules at review and close-out.** Keep checks, exact-commit approvals, and required releases; make their stops and outcomes visible.
5. **Switch projects and retire the old flow.** Verify the preview and replay live-run and pull-request cases before removing Go, pause, hold, First, and the old state readers.
