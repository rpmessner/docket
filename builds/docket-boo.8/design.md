# Home on another machine: two options

**A · Notice in the page.** Home names the machine beside the page title. A read-only label sits below it. When contact drops or the peer is too old, a box takes the label’s place, with the age or update instruction on the next line.

**B · Status strip under the tabs.** The same strip shows read-only, out of contact, or the older-docket notice. The age sits next to the warning, not at the far end of the strip. This is the placement picked for remote Triage.

**Pick B.** The strip tells you whether you can trust the page before you read its lanes. The Home body stays in exactly the same place when contact drops. A gives the update instruction more room, but its offline box pushes the work down.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.8/remote-home` — Add Home beside Board. Show Boathouse’s builds, its own On deck order, and its epics. No build or edit controls on Home. | [Board](design/before-remote-home.png) | [Home with read-only label](design/A-remote-home.png) | [Home with read-only strip](design/B-remote-home.png) |
| `docket-boo.8/offline` — Leave the last Home page visible, show how old it is, and offer no actions on it. | [Last Board](design/before-offline.png) | [Age in the page](design/A-offline.png) | [Age under the tabs](design/B-offline.png) |
| `docket-boo.8/older-docket` — Say why Home is unavailable and name the machine to update. | [Board, no Home](design/before-older-docket.png) | [Notice in the page](design/A-older-docket.png) | [Notice under the tabs](design/B-older-docket.png) |
| `docket-boo.8/other-tabs` — Keep Board and the other tabs working when the peer can’t send Home. | [List](design/before-other-tabs.png) | [List](design/A-other-tabs.png) | [List](design/B-other-tabs.png) |

All 12 pictures are native 1600 × 1000 light-theme captures from private Sway, built with Cargo’s normal `dev` profile. Before is `2c75c559` (#672). All runs use the same fictional Boathouse machine and Harbor records, isolated Herdr, and a stub forge. “Version unknown” on List belongs to the existing revision line; it is not the Home capability check.

The prototype hides the machine’s action and revision rows on Home. That moves the tab row when you go to List or Board. In the build, check whether the existing machine chrome can stay in place without reintroducing actions or a redundant status line. The narrow strip should wrap the age or recovery instruction below the warning rather than truncate it.

| Ticket check | Shown or tried in this round | Still to prove in the build |
| --- | --- | --- |
| Show the peer’s builds and start order; keep Board. | The fixture sends Harbor’s Home data in its own order: tide board lettering #1, winter sailing map #2. Both versions keep Board beside Home. | Compare what a real scratch peer publishes with its own Home, including project scope and actual slot start order. |
| Out of contact: the last page, its age, and no actions. | Disconnected after a successful read. Both keep the cards and show “Last Home read 4 min ago” without Home action controls. In B, the Home body is pixel-identical before and after. | Use the last successful Home read, not the general machine read. Check repeated failures, reconnect, first read, and keyboard actions, including with Decisions beside Home. |
| Older docket there: explain why Home is unavailable; other tabs work. | Omitted only Home from the fixture reply. Both show the notice. Opened List, Board, Graph, Timeline and Backlog. | Use an actual older scratch binary and verify its decision and approval tabs are unchanged. |
| Older docket here reads what a newer one sends. | The unchanged baseline read a fixture reply with the added Home payload and still opened Board and List. | Repeat against actual old and new binaries once the wire format is settled. |
| Use a scratch second machine; leave the work Mac alone. | Only the fictional peer and stub forge were used. | Run the real two-version check on scratch machines. The work Mac gets only its normal update. |
