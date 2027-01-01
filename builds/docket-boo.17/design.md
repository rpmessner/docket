# Narrow Home: two options

**A · One summary.** When Building and Finishing up are both empty, replace their boxes with “Nothing building or finishing up.” A lane with tickets keeps its normal layout.

**B · Two short lanes.** Each empty lane keeps its heading and zero count, with its explanation on the same line. A lane with tickets keeps its normal layout.

Both options list approved tickets in project order when Herdr is down. On deck says why start order is unavailable and leaves off place numbers. When the services answer, On deck uses the normal numbered order.

**Pick A.** At 1276 × 692, the first ticket starts 42 px higher than in B. A shows five ticket rows instead of four during the outage. B keeps the two lane headings easy to find, but the extra box and count for each empty lane take room from work you can open. Blocked still needs a scroll in this fixture because On deck is full.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.17/outage` · All projects in the 1276 × 692 split, with Herdr and forge reads unavailable. | [Main](design/before-outage.png) · [With boo.16’s unmerged warning](design/before-folded-outage.png) | [One summary](design/A-outage.png) | [Two short lanes](design/B-outage.png) |
| `docket-boo.17/healthy` · Same split with both services answering. On deck shows its numbered order. | [Main](design/before-healthy.png) | [One summary](design/A-healthy.png) | [Two short lanes](design/B-healthy.png) |
| `docket-boo.17/wide` · Full-width Home at 1600 × 1000 with both services answering. All four lanes stay side by side. | [Main](design/before-wide.png) | [A at full width](design/A-wide.png) | [B at full width](design/B-wide.png) |

Main is upstream `5ba95034` (#680). The extra outage baseline is the same Home with docket-boo.16’s unmerged folded warning. Use that frame to compare lane space: the warning strip is pixel-identical in the folded baseline and both options. All ten pictures are native release captures in private Sway, using the same dark theme and eight fictional projects. The Issue chat banner and Review desk are outside this change.

| Ticket check | What the pictures show and what to check in the build |
| --- | --- |
| Show a ticket on arrival with both services down. | Neither outage baseline shows a Home ticket without scrolling. Both options show `har-3` (Mark accessible routes) and more approved tickets. Repeat with no On deck tickets and a nonempty Blocked lane, and with only one of Building or Finishing up empty. |
| List approved tickets when Herdr is down, without implying a start order. | Both options show 8 in On deck and label the list as project order. The visible cards have no place badges. In the build, verify the full list excludes blocked and unapproved tickets, and check cold starts, stale data, and partial recovery. |
| Keep normal ordering when service reads work. | Both healthy pictures show the same visible numbered order as main. Check offline-to-online refresh in the same window in the build. |
| Leave the folded warning and wide layout alone. | The outage warning strip matches the folded baseline. The three wide pictures are pixel-identical. Recheck the existing Details and Try again behavior when building on docket-boo.16. |
