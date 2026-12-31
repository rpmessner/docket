# Triage on another machine: two options

**A · Read-only board.** First, In turn and Paused show the other machine’s work. Cards show their summary without a selection strip. The read-only note sits under Triage; when something goes wrong, the page puts the cause and next step together above the columns.

**B · Read-only reader.** A status strip under the tabs shows read-only, update needed, or disconnected. You can select a card to read what it waits for and what it holds up in the footer. There are no controls to change the work.

**Pick A.** The board reads as a snapshot, not an editor with missing buttons. The update instruction and the age of a disconnected page sit next to the warnings they explain. B keeps the columns still when contact drops and lets you inspect dependencies, but the age is easy to miss at the far edge of a wide window, and the footer reserves space even when there’s little more to read.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-8xg.5/read-only` — Replace remote Timeline with the machine’s own First, In turn and Paused. | [Timeline](design/before-read-only.png) | [Read-only board](design/A-read-only.png) | [Read-only reader](design/B-read-only.png) |
| `docket-8xg.5/too-old` — Explain why Triage is unavailable and which machine needs an update. | [Timeline](design/before-too-old.png) | [In the page](design/A-too-old.png) | [Under the tabs](design/B-too-old.png) |
| `docket-8xg.5/offline` — Keep the last page visible and say how old it is. | [Cached Timeline](design/before-offline.png) | [Age beside the warning](design/A-offline.png) | [Age at the end of the strip](design/B-offline.png) |
| `docket-8xg.5/other-tabs` — A machine too old for Triage can still show its other tabs. | [List](design/before-other-tabs.png) | [List](design/A-other-tabs.png) | [List](design/B-other-tabs.png) |

All 12 pictures are native 1600 × 1000 light-theme captures from private Sway. Each uses the same fictional Harbor tickets, a stub forge, and the fictional Boathouse machine from an isolated Herdr fixture. Current main is `57b6eaf5` (#671). All captures use the normal Cargo `dev` profile. The separate “Version unknown” line is existing machine chrome; it is not the prototype’s Triage capability check.

| Ticket check | Shown or tried in this round | Still to prove in the build |
| --- | --- | --- |
| The remote page shows that machine’s own three columns, with no edit controls. | Both options show Boathouse’s First order, one paused blocker, and two In turn cards. In B, selecting the paused card changes only the footer. | Compare a real peer’s published snapshot with its local Triage, including order, filters and reasons. Check that mouse and keyboard cannot edit, drag or reorder remote work. |
| A peer too old for Triage says so; its other tabs still work. | Both options show the warning with the fixture capability absent. Opened List and confirmed the tickets still show; Board, Graph and Backlog remain reachable. | Exercise a real old peer and check the other ticket and decision tabs end to end. |
| Out of contact: keep the last Triage page and show its age. | Disconnected the fixture after a successful read. Both retained the same cards and showed elapsed time. | Age the last successful **Triage** snapshot, not the general machine read. Check that failed reads don’t reset it, that a new read replaces it, and that never-read and partial states are distinct from an empty list. |
