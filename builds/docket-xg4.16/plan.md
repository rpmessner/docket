# One status vocabulary (docket-xg4.16)

## Goal
Every ticket view in the window names a ticket's state with the same five words, in the same order, with the same mark.

## Why
The design critique of 2026-12-17 (F3) found one ticket reading Ready in List, "in progress" in its epic's Children and "claimed, nothing running" in the reader, and another reading Building on Timeline and Ready in List. The owner can't trust a status that changes with the screen. Success: a ticket reads the same on List, Board, Graph, Timeline and the reader, and a stalled build is visible as such instead of passing for Ready.

## Non-goals
- No change to ticket files: open, in progress and closed stay the stored status, and the CLI (`docket check`, `docket show`) keeps its wording.
- No change to pull request words (Mergeable, Conflicts, Sent back, Approved), except where they borrow a ticket word (decision 5).
- No new colours or shapes beyond what the visual system spec (docket-xg4.15) allows; the marks are picked as pictures.
- Failure even if it works: any view that still shows "open", "in progress", "closed" or "claimed, nothing running" as a ticket's state.

## Decisions
1. **Five ticket states everywhere (owner).** Blocked, Ready, Building, Stalled, Done. Each has one colour and one shape or word, per visual system decision 3.
2. **Stalled (owner).** A ticket claimed for a build with nothing running. It is its own state, not Ready. The footer's "N stalled" counts exactly these tickets.
3. **No raw file status in views (owner).** The reader header and its Children, Waiting on and Unblocks lists use the five states. Backlog stays a place (the Backlog tab), not a state word.
4. **One order (owner).** Blocked, Ready, Building, Stalled, Done in Board sections, List filters, the Graph toolbar and legend, and Timeline.
5. **Pull request words stay separate (owner).** Pull request cards never use ticket words; the All projects bar that says "Ready" for a mergeable pull request says "Mergeable".
6. **Epics (owner).** An epic does not take one of the five states. It shows its progress count ("3 of 5 done"), and Blocked only when every open child is blocked.
7. **One derivation (agent call).** A single function gives a ticket's state, and every view calls it. First match wins:

   | Condition | State |
   | --- | --- |
   | closed | Done |
   | a build terminal for it is running | Building |
   | claimed, nothing running | Stalled |
   | an open blocker | Blocked |
   | otherwise | Ready |

   Stalled ranks above Blocked because it needs the coordinator's action either way.

## UI states and copy
- List, Board, Graph, Timeline, reader: the state word and mark only; no "claimed, nothing running" line.
- Board: a Stalled section between Building and Done, hidden when empty, as the other sections are.
- Footer: "N stalled" unchanged, counting decision 2's tickets.
- Epic rows: "3 of 5 done", plus the Blocked mark when decision 6 applies.

## Acceptance checks
- A window test with one ticket in each of the five conditions shows the same word on List, Board, Graph, Timeline and the reader. Baseline: today the claimed ticket reads Ready on List and "claimed, nothing running" on Board.
- A text search of the window's view code finds no raw status ("open", "in progress", "closed") shown as a ticket state, and no "claimed, nothing running".
- Graph toolbar, legend, Board and List filters list the states in decision 4's order.
- The footer's stalled count equals the number of Stalled tickets in a fixture.
- From outside the code: the owner picks the pictured Stalled mark and the reader's Children list before they build.

## Verification plan
Unit tests for the derivation table; window input tests through real rendering for the cross-view check; before and after captures (made-up data, 658 and 1198 wide) of List, Board, Graph, Timeline and the reader.

## Ask-first boundaries
- Any change to stored ticket status or CLI wording.
- A sixth state, or merging two.
- Changing what an epic shows beyond decision 6.

## Left to the builder
Where the derivation function lives, and how existing per-view code moves onto it. The Stalled mark and colour come to the owner as picture options.
