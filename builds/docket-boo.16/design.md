# Home warnings during an outage

**A · Inline disclosure.** One warning sits between the Home heading and the lanes. Details opens the original notices in place. Try again stays visible whether Details is open or closed.

**B · Status strip.** The warning sits under the ticket tabs in `reader_status`. Details opens a panel over Home without moving the lanes. Try again stays in the strip.

**Pick A.** The warning reads as part of Home, and the reasons appear directly beneath it instead of covering the heading and ticket titles. B keeps the warning visible while you scroll and leaves about 10 px more room for tickets when closed. In the narrow split, its open panel covers most of the ticket pane. A pushes ticket rows out of view while Details is open, but folding it again returns the rows without a panel to dismiss.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.16/wide` · Fold ten notices into one line above the lanes at 1600 × 1000. | [Before](design/before-wide.png) | [A](design/A-wide.png) | [B](design/B-wide.png) |
| `docket-boo.16/split` · Keep a ticket row visible without scrolling in the 1276 × 692 split. | [Before](design/before-split.png) | [A](design/A-split.png) | [B](design/B-split.png) |
| `docket-boo.16/details` · Read the original reasons for all eight projects and use each notice's Try again. Current main has no disclosure; scroll to reach the last notices. | [Before](design/before-details.png) | [A](design/A-details.png) | [B](design/B-details.png) |
| `docket-boo.16/recovered` · Try again clears Home's warning after both reads succeed. | [Before](design/before-recovered.png) | [A](design/A-recovered.png) | [B](design/B-recovered.png) |

The before build is upstream main at `0ddc08a4` (#678), before Board retirement. All 12 pictures are native release captures in private Sway with the same light theme and eight fictional projects. The Review desk's separate warnings and the issue-chat banner are outside this change.

| Ticket check | Evidence and build follow-up |
| --- | --- |
| One warning with Try again; Home shows real rows on arrival. | Both options show `har-4` in Finishing up in the split without scrolling; current main shows no Home tickets. Repeat after `docket-boo.9` lands. Include a fixture with no Finishing up cards, with real Blocked rows, so the check cannot pass merely because the first lane has a card. |
| Keep the wording, per-project reasons and each Try again. | The open pictures show both shared notices and eight named recent-merge failures. In the build, verify Tab, Enter and Space, visible focus, a bounded list for more projects, and long reasons that wrap without hiding Try again. |
| Retry without losing tickets. | In each release build, restore the socket and forge stub, then click the existing Try again. Home keeps `har-4`, removes the warning, and fills On deck. In the build also check one service recovering while the other is still offline, and a retry that fails. |
| Warm All projects switches show rows as quickly as Board in the outage. | Not measured in this round. Re-run [boo.9 round 2](../docket-boo.9/report.md#round-2-shared-window-snapshot) with the pinned Board release (`0ddc08a4`) and the approved Home build. Alternate paired releases at 1276 × 692 with the same eight-project fixture and caches on both sides, Herdr unavailable and forge reads refused. Take six warm switches per build. Start at the scope switch; stop at the first native frame with All projects and a real Home ticket or Board epic row. Require all six settled Home frames to show a row and Home's warm median to be no slower than the paired Board median. Report cold starts and control replies separately; a control reply or a visible lane heading does not count as a populated frame. |
