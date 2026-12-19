# Board section order and Finished size (docket-xg4.20)

## Goal
The Board's epic overview lists sections in urgency order, with Finished last and short, so open work is never pushed off screen by finished epics.

## Why
The design critique of 2026-12-17 (F8) found that on a repo with no active epics, Finished (8 rows) sat above Outside epics, pushing 2 building tickets off the bottom of the screen. The owner opens the Board to see what is moving. Success: open and building work shows first, and finished epics take little room.

## Non-goals
- No change to how epics are grouped (Active, Cross-blocked, Idle, Finished) or to the filter chips.
- No change to epic tiles other than Finished rows.
- No change to the Board inside an epic.
- Failure even if it works: Finished taking more room than open work on a repo with both.

## Decisions
1. **Urgency order (owner).** Sections run Active, Cross-blocked, Idle, then Outside epics whenever any open ticket has no epic, then Finished last. Today Outside epics comes after Finished.
2. **Finished shows three (owner).** Finished lists at most 3 epics, most recently finished first, followed by "Show all N" when there are more. Expanded, it ends with "Show fewer". The choice is kept per repo while the window is open.
3. **Compact Finished rows (owner).** A Finished row is one line: the epic title and "N of N done", with no status columns.
4. **Filter still shows all (agent call).** With the Finished filter chip selected, Finished shows every finished epic. The three-row limit applies only in the All view.
5. **Keyboard and scroll (agent call).** Moving through tiles with the keyboard and revealing a tile follow the new order, and the "Show all N" row is reachable by keyboard.

## UI states and copy
- A repo with no finished epics shows no Finished section.
- Three or fewer finished: all shown, with no "Show all".
- More than three: three rows then "Show all 8"; expanded, all rows then "Show fewer".
- Header: "Finished · 8" keeps the full count.

## Acceptance checks
- A window test on a repo with no active epics, 8 finished and 2 building unassigned tickets at 658 and 1198: Outside epics, with its 2 building tickets in view, comes before Finished. Baseline: today Finished comes first and the building tickets are off screen.
- Finished shows 3 rows and "Show all 8". Expanding shows 8. The choice survives switching tabs and comes back on reselecting the repo.
- The Finished filter shows all 8.
- Finished rows are one line each.
- From outside the code: the owner picks the pictured compact Finished section before it builds.

## Verification plan
Window input tests through real rendering for order, the limit, expand and the filter. Before and after captures (made-up data, 658 and 1198 wide, dark and light) of the critique's case.

## Ask-first boundaries
- Changing epic grouping rules.
- Saving the expanded choice across restarts.
- Changing other sections' rows.

## Left to the builder
The "Show all" control's form within the kit's link or tool styles. The look of the compact Finished section comes to the owner as picture options.
