# Triage: two options for the three columns

**A · Equal columns.** First, In turn, and Paused get the same width. Each blocker fits on one line when space allows. Select the First card to see the full names in the strip.

**B · More room for First.** First gets about 45% of the width when the columns sit side by side. Each blocker puts its reason above its ticket name, with the count and Resume beside the name. In turn and Paused have less room, so some titles wrap sooner.

**Pick B.** With the Review desk open, you can read which ticket you paused and which needs approval without clicking. Extra height on the blocked First card is worth it: those are the names you came here to find. Both options stack the columns at narrow widths and keep the selected card's strip at the bottom.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-8xg.3/triage-tab` — Triage goes beside Timeline. Cards show their age as plain text in First, In turn, or Paused. | [Timeline](design/before-board.png) | [Triage](design/A-board.png) | [Triage](design/B-board.png) |
| `docket-8xg.3/blocker-reasons` — A First card shows its top two reasons and "and N more". The strip shows what the selected card waits for and holds up, with counts. | [Waiting on, in the ticket reader](design/before-dependencies.png) | [Selected blocker](design/A-dependencies.png) · [Count tooltip](design/states/A-tooltip.png) | [Selected blocker](design/B-dependencies.png) · [Count tooltip](design/states/B-tooltip.png) |
| `docket-8xg.3/strip-actions` — Do first or Not first, Pause or Resume, and the order arrows sit in the strip. Less-used actions go in the shared ⋯ menu. | [Actions in the ticket reader](design/before-actions.png) | [⋯ menu](design/A-actions.png) | [⋯ menu](design/B-actions.png) |
| `docket-8xg.3/pause-impact` — The warning names the First choice that will wait. After confirmation, that First card says "You paused this" with Resume, and the strip offers Undo. | [Ticket pause warning](design/before-pause-warning.png) · [Paused dependency](design/before-paused.png) | [Warning](design/A-pause-warning.png) · [Paused and Undo](design/A-paused.png) | [Warning](design/B-pause-warning.png) · [Paused and Undo](design/B-paused.png) |

The comparison uses 1600 × 1000 light-theme captures from ordinary native builds in private Sway. The baseline is upstream main at `82dc6e79` (#665). Harbor and Beacon are fictional; Herdr returns an empty roster on a private socket, and the app has no route to a live forge. Both options reuse the shared controls and row menu. Neither removes Timeline or changes Home, Graph, scheduling, or pause records.

## Ticket checks

| Check | A | B |
| --- | --- | --- |
| Every action by button and keyboard, with Undo | Partial. The fixture supports selecting, changing First, reordering, pausing, resuming, and Undo. The shared menu opens; Close as stale and the real action destinations aren't wired. Full keyboard coverage belongs to the build. | Same. The menu opened, but arrow-key highlight movement was not observed in the private-session check. |
| Reasons agree with Home | Not verified. This round uses example reasons, not the real cause read. At the pictured split width, A cuts off blocker names on the card; the strip gives the full names. | Same data gap. B keeps both example names visible on the card at the large and normal split widths. |
| Every message in "What the page says" | All eight are pictured, including "Nothing is holding this up" on the main view. Error and cycle views are fixture states, not induced failures. | Same. |
| Large, normal, and narrow, dark and light | Six captures below. | Six captures below. |
| Tooltip on each reason count | The shared reason row adds "Holds up N tickets" to every count. The picture shows the hover text. | Same. |
| Spec check 5: pause a blocker | The warning names Open the east pier. On confirm, Test the mooring lines moves to Paused and appears on the First card with Resume; its full name is in the strip. Undo restores the fixture. | Same, with the full blocker name also visible on the card. |
| Spec check 7: no slower than Board with 150 open tickets | Not measured. The fixture has 12 tickets and does no production Triage read. | Same. |

### Sizes and themes

| Size | A light | A dark | B light | B dark |
| --- | --- | --- | --- | --- |
| Large, 1600 × 1000 | [Light](design/A-board.png) | [Dark](design/sizes/A-large-dark.png) | [Light](design/B-board.png) | [Dark](design/sizes/B-large-dark.png) |
| Normal, 1280 × 900 | [Light](design/sizes/A-normal-light.png) | [Dark](design/sizes/A-normal-dark.png) | [Light](design/sizes/B-normal-light.png) | [Dark](design/sizes/B-normal-dark.png) |
| Narrow, 760 × 900 | [Light](design/sizes/A-narrow-light.png) | [Dark](design/sizes/A-narrow-dark.png) | [Light](design/sizes/B-narrow-light.png) | [Dark](design/sizes/B-narrow-dark.png) |

### Page messages

| State | A | B |
| --- | --- | --- |
| Reading tickets and builds | [A](design/states/A-reading.png) | [B](design/states/B-reading.png) |
| Nothing first and nothing paused | [A](design/states/A-first-time.png) | [B](design/states/B-first-time.png) |
| Nothing holds up a First choice | [A](design/A-board.png) | [B](design/B-board.png) |
| No open work | [A](design/states/A-empty.png) | [B](design/states/B-empty.png) |
| Can't read a project | [A](design/states/A-unreadable.png) | [B](design/states/B-unreadable.png) |
| Couldn't save | [A](design/states/A-cannot-save.png) | [B](design/states/B-cannot-save.png) |
| Waiting for each other | [A](design/states/A-circle.png) | [B](design/states/B-circle.png) |
