# One epic on Home: two options

**A · Epic header.** The epic gets its own heading with the project, ticket number, and closed count. Start epic coordinator sits in the same band. The lanes and the epic's Landed list sit below it. The work table stays on unfiltered Home.

**B · Home filter.** The epic name and closed count sit in a chip next to Home. Start epic coordinator sits beside the chip. Below the lanes, a Sub-epics table gives you a way to drill down without going back first.

**Pick A.** The epic name is the first thing you read, so it's clear that even the short or empty lanes belong to that epic. B gives the lanes 78 pixels more room and makes sub-epics easier to open, but the small chip is easier to miss. In either option the Home link and Esc hint stay above the scrolling lanes.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.7/busy` · Click Tide station rollout. The blocker outside the epic still has a name; expand it to see the two tickets it holds up. | [Ticket drawer](design/before-busy.png) | [Epic header](design/A-busy.png) | [Home filter](design/B-busy.png) |
| `docket-boo.7/idle` · Winter crossing plans has nothing moving. The empty lanes tell you why, and Blocked names the wait. | [Ticket drawer](design/before-idle.png) | [Epic header](design/A-idle.png) | [Home filter](design/B-idle.png) |
| `docket-boo.7/empty` · Visitor desk refresh has no tickets. Show “No tickets yet.” instead of four empty lanes. | [Ticket drawer](design/before-empty.png) | [Epic header](design/A-empty.png) | [Home filter](design/B-empty.png) |
| `docket-boo.7/return` · After opening Tide station rollout midway down Home, press Escape. Both options also return here from the Home link. | [Back from the drawer](design/before-return.png) | [Back from A](design/A-return.png) | [Back from B](design/B-return.png) |

All 12 pictures are 1600 × 900 light-theme captures from normal dev builds in private Sway. Current main is `2c75c559` (#672). Every capture uses the same fictional Harbor repo, isolated Herdr, and stub forge.

| Ticket check | What the prototype showed |
| --- | --- |
| Include nested tickets and name outside causes | Both busy views include work from Pier sensor checks. The expanded group names the dock access plan (`hbr-70`) and shows the two held tickets inside Tide station rollout, not the third ticket in Winter crossing plans. |
| Return to the same scroll position | Both Escape and the Home link returned pixel-for-pixel to the view captured before entry, at a nonzero scroll offset. |
| Keep the epic on Graph and back | Clicking Graph selected `hbr-20`. Clicking the Home tab returned to the same filtered view in each option. |
| Start the epic's coordinator | Both buttons passed `--scope hbr-20` for Harbor to the fake launcher. No coordinator was launched. |
| Cover busy, idle and empty | All three states are pictured above, with the same epic opened on current main for each comparison. |
