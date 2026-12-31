# Home replaces Board: two options

**A · Filter strip.** Graph’s epic map keeps All, Active, Cross-blocked, Idle and Finished visible in one row labeled **Epic status**.

**B · Filter menu.** Graph’s epic map puts those choices in a right-aligned **Epic status** menu. The trigger shows the current choice even when the menu is closed.

**Pick A.** The filter sits beside the results it controls, and each choice takes one click. The five choices fit in the pictured split pane without covering any cards. B makes the toolbar quieter but adds a click and covers part of the first row when open. The split at 1600 × 1000 leaves enough room for either option; check a narrow split before shipping A.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.9/local-tabs` — Home is the first ticket tab and replaces Board’s epic map and lanes. | [Board](design/before-local-tabs.png) | [Home](design/A-local-tabs.png) | [Home](design/B-local-tabs.png) |
| `docket-boo.9/remote-tabs` — The other machine’s ticket tabs keep read-only Home and drop Board. | [Board beside Home](design/before-remote-tabs.png) | [Home](design/A-remote-tabs.png) | [Home](design/B-remote-tabs.png) |
| `docket-boo.9/stuck-count` — Click **1 stuck** in the local footer. Home opens at the top, where Stuck is already first. | [Filtered List](design/before-stuck-count.png) | [Home at the top](design/A-stuck-count.png) | [Home at the top](design/B-stuck-count.png) |
| `docket-boo.9/graph-filter` — With Board’s filters gone, Graph’s epic map still offers all five choices. | [Existing strip](design/before-graph-filter.png) | [Labeled strip](design/A-graph-filter.png) | [Open menu](design/B-graph-filter.png) |
| `docket-boo.9/graph-applied` — Cross-blocked leaves only Winter sailing guide in the grid. The active choice stays visible. | [Selected chip](design/before-graph-applied.png) | [Selected chip](design/A-graph-applied.png) | [Selected value](design/B-graph-applied.png) |

All 15 pictures are 1600 × 1000 native captures from private Sway. The dark theme, fictional Harbor tickets, isolated Herdr and stub forge are the same across runs. Before is `origin/main` at `5260beff` (#677); all three use the normal Cargo dev profile and leave Timeline as main has it.

The filtered Graph still says **All epics** next to **Approve 1** in every version. That line describes the existing batch action, not the filtered grid; neither option changes what gets approved. In A, carry the visible selection through to keyboard focus and give it a non-color cue in the build. In B, retain the checkmark and test opening, dismissal and focus return. No new typography or palette is needed.

| Ticket check | Design evidence | Build verification |
| --- | --- | --- |
| Home first; no Board or Board-only filters | Cold local start and both tab rows pictured. Restored a saved Boathouse Board tab into Home without clicking Home. | Exercise saved local and remote Board state, including back/forward and relaunch. Remove Board renderers, lanes and Board-only controls; preserve the surviving tabs and List filters. Test remote Home with peers that do and don’t send Home data. |
| Footer opens Home at the top | Clicked from Timeline; also scrolled All projects Home beyond Stuck, clicked again and verified Stuck reappeared at the top. | Assert the count and Stuck rows agree and scope is unchanged when starting from another tab or an epic. Verify keyboard activation and the other machine’s footer behavior. |
| Agents’ `board` command opens Home | The prototype returned Home in both project and All projects scope. | Keep the command spelling; exercise it against the built window after startup and from another tab. |
| Graph keeps filters and the shared epic | Both options applied Cross-blocked. Opening Ferry terminal refresh from Home and switching to Graph kept the same epic. | Check all five values in project and All projects scope, keyboard navigation, filter state, links between epics, and the Home-to-Graph handoff. |
| All views agree on every open ticket (check 1) | The failed ramp-sign build appears as Stuck on Home and in the footer; this fixture does not establish full parity. | On the tracked projects, compare ticket ID, state and reason from Home, List, Graph, Timeline, the ticket reader and the read-only command against one shared snapshot and clock. Report missing or differing IDs. |
| All projects Home no slower than Board (check 9) | Not timed in this round. The [saved Board baseline](../docket-boo.1/report.md#scratch-board-baseline) is 1,708.7 ms cold and 40.45 ms warm (medians). | Repeat the saved `board` → `all-projects` test on the same machine with a private copy of the project set, slot history and checkpoint, matching build profile and Herdr mode. Run at least 3 cold starts and 6 warm scope switches. Compare the same control-response endpoint against the saved medians, and separately time the first populated frame for both Board and Home so a loading skeleton can’t pass. If the 200 ms poll delays warm entry, render from the last complete shared snapshot for that scope and refresh off the UI thread; then rerun both timings. |
| README and main spec | No docs changed for production in this round. | Replace Board descriptions with Home and note that `board` remains an agent alias. Retain Graph’s epic map and filters in the docs. |
