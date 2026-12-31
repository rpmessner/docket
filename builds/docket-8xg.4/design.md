# Triage drag and epic tickets: two options

**A · Tickets inside the card.** Open **3 tickets** on an epic to see its tickets and their actions directly below the epic title. The other columns stay put, but cards below the epic move down.

**B · Tickets in the bottom strip.** The same control opens the ticket list alongside **Waits for** and **Holds up**. Card positions stay put, but the strip takes more height.

**Pick A.** The tickets and their buttons sit next to the epic they belong to. That makes it easier to tell whether **Pause** acts on the epic or one ticket. B preserves the board's card positions, which is useful for sorting, but sends you from the Paused column down to the strip to act. Keep A's ticket list bounded so a long epic does not push the rest of its column far down.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-8xg.4/drag`: The ferry landing card follows the pointer. A line between the First cards marks the insertion point. | [Select the card](design/before-drag.png) | [Carry the card](design/A-drag.png) | [Carry the card](design/B-drag.png) |
| `docket-8xg.4/drop-refused`: If the move can't be saved, the card returns to In turn and the strip says what happened. | [In turn](design/before-drop-refused.png) | [Returned card](design/A-drop-refused.png) | [Returned card](design/B-drop-refused.png) |
| `docket-8xg.4/pause-review`: Dropping on Paused opens the same question as **Pause**. The epic stays in In turn until you confirm. | [Open with Pause](design/before-pause-review.png) | [Open by dropping](design/A-pause-review.png) | [Open by dropping](design/B-pause-review.png) |
| `docket-8xg.4/epic-first`: Put **Seal the roof before winter** in First. The boathouse epic and its other two tickets stay paused. | [Select the epic](design/before-epic-first.png) | [Tickets inside the card](design/A-epic-first.png) | [Tickets in the strip](design/B-epic-first.png) |
| `docket-8xg.4/epic-child-pause`: Pause **Replace the handrail**. The ferry landing epic and its other tickets stay in turn. | [Select the epic](design/before-epic-child-pause.png) | [Tickets inside the card](design/A-epic-child-pause.png) | [Tickets in the strip](design/B-epic-child-pause.png) |

## Ticket checks

| Check | What the preview showed |
| --- | --- |
| Drag across columns and reorder First | Moved the ferry landing from In turn to First, from #2 to #1 and back, then returned it to project order in In turn. |
| Refused move and Escape | An injected save refusal left the card in its original position and showed a message. Escape removed the carried card and insertion line without moving anything. |
| Drop an epic in Paused | Drag and button opened the same question. Cancel left the card in place. Confirm moved the epic out of First and into Paused in the one-project check. |
| Put one ticket first inside a paused epic | The roof ticket says **First #3 · Epic stays paused**. Its siblings say **Paused with epic**. The preview does not start a build. |
| Pause only one ticket in an epic | The review counted one ticket, and the confirmed handrail shows **Paused on its own**. Its siblings still say **In turn**. |
| All projects and one project | Captured both options in All projects. Repeated drag checks with the Harbor tab selected and with only Harbor configured. The existing Triage board still lists Beacon when both are configured and the Harbor tab is selected. |

All 15 pictures are 1600 × 1000 light-theme captures from private Sway. All three runs use the same fictional Harbor and Beacon data, an isolated Herdr, a stub forge, and the normal `dev` build profile. Current main is the upstream tip `57b6eaf5` (#671).

The pictures settle where the epic tickets go. The build still needs to verify real save refusal and Undo, keyboard access to all actions, and that the scheduler lets just the chosen ticket run. Check A at narrow sizes and with long epics before shipping. The prototype keeps changes in memory.
