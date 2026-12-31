# Triage after Timeline: two menu placements

**A · One action row.** The selected card's ⋯ sits next to Do first, Pause, and any order arrows. The menu opens up, clear of the window footer.

**B · Menu by the title.** The ⋯ gets the top-right corner of the strip. Do first and Pause move to their own row below the selected title. The menu opens up here too.

**Pick A.** The closeness of ⋯ to Pause tells you where to look for the rest of the selected card's actions. B gives the title more room but leaves the icon on its own across the strip and takes 40 px more height in the pictured state. Keep the existing shared Undo row in either option.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-8xg.6/local-tab` · Timeline and Still wanted leave the local window. A saved Timeline view opens on Triage. | [Timeline](design/before-local-tab.png) | [Triage](design/A-local-tab.png) | [Triage](design/B-local-tab.png) |
| `docket-8xg.6/remote-tab` · Timeline leaves the Boathouse tab. Triage stays read-only. | [Boathouse](design/before-remote-tab.png) | [Boathouse](design/A-remote-tab.png) | [Boathouse](design/B-remote-tab.png) |
| `docket-8xg.6/card-menu` · Move to Backlog and Close as stale live in the selected strip. Current main already offers both in Triage as well as on Timeline. | [Existing menu](design/before-card-menu.png) | [One action row](design/A-card-menu.png) | [Menu by the title](design/B-card-menu.png) |
| `docket-8xg.6/undo` · After parking the approved example epic, the strip keeps that epic selected and offers Undo. | [Existing Undo](design/before-undo.png) | [Undo](design/A-undo.png) | [Undo](design/B-undo.png) |

All pictures are native 1600 × 1000 light-theme captures in private Sway. Both builds use the normal dev profile and the same fictional Harbor project, isolated Herdr, and stub forge. Current main is `07b68c1b` (#676). The peer version notice comes from the scratch builds.

| Ticket check | Design-round result |
| --- | --- |
| Timeline gone locally and on another machine's tab | Shown in both options. Remote Triage still has no edit actions. |
| Move to Backlog, Close as stale, Still wanted | Both options open the shared menu with only Move to Backlog and Close as stale. I opened and canceled the close confirmation in each. |
| Undo | I parked and restored the approved example epic in both options. Current main did not offer Undo when I parked a directly approved standalone ticket. The build needs to reconcile the ticket's Undo requirement with the existing rule against re-granting approval from an ordinary receipt. Verify Undo for both actions and cover directly approved, inherited, and unapproved work. |
| Window last on Timeline opens on Triage | I launched both options from a saved local Timeline session. Main returned to Timeline. |
| No unused Timeline code or window commands remain | Build check. The prototype removes the visible entry points but does not delete the Timeline implementation or wire action. |
| README describes Triage and Pause. `docket triage` keeps all actions. | README and CLI regression check are for the build. The prototype touches neither. |
