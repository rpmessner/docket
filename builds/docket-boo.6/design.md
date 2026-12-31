# Home below the lanes: two options

**A · Work table, stacked days.** Epic names, closed counts and reasons have fixed columns. Standalone tickets follow their project’s epics and use the same name and state alignment. Landed gives each day the full width of its panel, with Today above Yesterday.

**B · Inline progress, parallel days.** Each epic’s count sits next to its name, followed by what is moving or holding it up. Landed puts Today and Yesterday side by side. Expanding Today does not move Yesterday, but each day has less room for titles.

**Pick A.** The main reason to look below the lanes is to compare progress and see what is holding work up. A lets you scan those facts without rereading the epic names and leaves more room for Landed titles. B is shorter before expansion and is the better choice if comparing the two days matters more.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.6/epic-progress` — One row per epic with its closed count, activity and main blocker. Nested epics appear under their parent. | [Home](design/before-overview.png) · [Graph counts](design/before-graph-map.png) | [Aligned columns](design/A-overview.png) | [Inline counts](design/B-overview.png) |
| `docket-boo.6/other-work` — Every open ticket outside an epic gets its own line with its state and reason. | [All projects](design/before-overview.png) · [One project](design/before-project.png) | [All projects](design/A-overview.png) · [One project](design/A-project.png) | [All projects](design/B-overview.png) · [One project](design/B-project.png) |
| `docket-boo.6/epic-actions` — The shared ⋯ menu opens the existing Backlog and Close epic confirmations on Home. | [Home](design/before-overview.png) · [Existing close confirmation](design/before-graph-close.png) | [Menu](design/A-epic-menu.png) · [Park](design/A-epic-park.png) · [Close](design/A-epic-close.png) | [Menu](design/B-epic-menu.png) · [Park](design/B-epic-park.png) · [Close](design/B-epic-close.png) |
| `docket-boo.6/landed` — Today and Yesterday show a count and up to five tickets. One click shows the rest for that day. Neither shows times. | [Home](design/before-overview.png) | [Stacked days](design/A-overview.png) · [Today expanded](design/A-landed-expanded.png) | [Parallel days](design/B-overview.png) · [Today expanded](design/B-landed-expanded.png) |
| `docket-boo.6/empty-sections` — Work and Landed each explain why there are no rows. | [Quiet project](design/before-empty.png) | [Quiet project](design/A-empty.png) | [Quiet project](design/B-empty.png) |

## Ticket checks

| Check | A | B |
| --- | --- | --- |
| Moving, held, finished but not closed, then not started; owner project order | Shown: Harbor precedes Atlas, matching the saved order. The moving parent carries its held child with it. Inside Harbor, the finished epic precedes the not-started and empty epics. | Same order. |
| Graph count, nested epic and no tickets | Shown: Tide station rollout is 1/4 and its indented child is 0/1, matching Graph’s direct-child counts. Visitor desk refresh says “No tickets yet”. | Same counts, nesting and words; counts sit beside names. |
| Move to Backlog and Close epic keep their confirmation | Opened both from the shared menu; the existing reason editor and Confirm/Cancel appear. No changes submitted. | Same controls; no changes submitted. |
| Landed counts, five latest, one click for the rest, no times | Today shows five of eight; Yesterday shows four of four. Clicked to reveal all eight and clicked again to collapse. Yesterday moves down when Today expands. | Same counts and clicks; Yesterday stays put. |
| Merge and close moves the ticket to Landed (spec check 5) | **Not demonstrated.** Uses pre-closed fixture tickets. The build must prove that merged but unclosed work stays in Finishing up and only moves to Landed on close. | Same gap. |
| “No open work.” and “Nothing landed today or yesterday.” | Both shown in the Quiet project. | Both shown in the Quiet project. |

The overview also shows all seven standalone tickets across Harbor and Atlas, including those waiting for approval, and notes the omitted parked project. **Preview-only:** the held epic summaries and the two named On deck / Blocked examples use planted preview facts; the lanes stay untouched. Landed uses the fixture’s known closure order. The build must get live states and blocker totals from the shared ticket-state read, and derive close order from Git. Graph, the existing lanes and the action confirmations are unchanged by the design.

All pictures are native 1600 × 1000 light-theme captures from normal builds in private Sway, with fictional repos, a private Herdr socket and a local forge stub. Before is main at `6307c4ec`. At smaller widths both designs put Landed below work; B’s two days stack. Narrow and dark captures are left to the build.
