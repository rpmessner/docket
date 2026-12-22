---
id: docket-1ph.9
title: "Review desk does not fit the sidebar's real width, and its heading is drawn as a one-tab tab bar"
type: bug
status: closed
priority: 0
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: docket-1ph.8
labels: ["design"]
created: 2026-12-21
closed: 2026-12-21
close_reason: "Merged as pull request 498: the Review desk has a Queues menu and queue/item tabs in place of the second tab bar, per the owner pick Queue and item tabs; gate exit 0 at 61fe8d89."
stage: "end"
---

## For you
The right-hand panel says "Review desk" as a plain heading, as in the pictures you approved, with the queue selector and History on the right. No tab bar with a single tab, and at narrow width no second tab bar under Tickets and Decisions.

## How to check
Before and after captures at 1198 dark and 658 light, compared with the approved mockups on pr-assets (docket-1ph.8/*/review-desk.png): the heading has no underline, count badge or unread dot styled as a tab. The total and unread count either sit somewhere that is not a tab or are dropped where the queue selector already shows them. At 658 light there is one tab bar (Tickets and Decisions), not two. The corrected pictures are on the pull request for the owner before it merges.

## Visual change
Yes

## Details
Reported 2026-12-21 by the owner through the work_mac owner chat, against docket-1ph.8 (pull request 494, merged at 87e8c8a9). The owner is angry about it: a one-tab tab bar has no purpose and was never in the approved pictures.

Confirmed in code: `review_desk_header` in `crates/docket-window/src/view/needs_you/chrome.rs` builds the title with `panes::tab(t, "Review desk", ...)`, adding the count badge (`t.dot`) and the unread spot. The pull request body listed its differences from the pictures and did not name this one, and the coordinator review did not catch it.

The approved look already exists (the 1ph.8 mockups), so no new options are needed: the design step is the corrected before and after pictures.

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg, from the owner through the work_mac owner chat: scope grows. The Review desk was designed and checked at full width (1198 dark inside a 1758 window, 658 light as the whole window), but in use it is the right-hand sidebar, and the side-by-side queue and reader do not fit at the sidebar's real width. This is a full design round, not a tweak: measure the real right-pane width at the default divider position and at typical window sizes, and draw the desk at those widths with a realistic amount of work. Show how the queue and the open item share the space; one option is the queue in the sidebar with the item opening in the main area. Every option has the plain Review desk heading (the one-tab fix is folded in). The owner picks from the pictures before anything is built.
- 2026-12-21 user: 2026-12-21 coordinator t5cg, owner direction through the work_mac owner chat: do not revert; go forward from the merged desk. This replaces 'plain heading in every option' above. The one-tab bar either does a real job in fixing the sidebar layout or it goes. One way it could earn its place: at sidebar width its tabs switch between the queue and the open item (for example 'Questions · 5' and the open item's title), replacing the back button and the side-by-side split that does not fit. If no option like that holds up, remove the bar and draw the plain heading from the mockup. The pictures show both at real sidebar widths; the owner picks before build.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: owner, answering the docket-2tn pictures (docket-q-2a9885254948f5f9): "neither, we dont need a tab bar with one tab, much less a secondary tab bar w/ two". When a research result waits, the desk header shows two tabs, Review desk and Results, as a second tab bar under Tickets and Decisions. The design round must cover that state too: where Results lives when there is no secondary tab bar.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: owner, answering the docket-xg4.35 pictures (docket-q-c571725ac97510b1): "I hate the tabs, we dont need two tab bars for three tabs". Third statement of the same finding today. Two builds (docket-2tn, docket-xg4.35) are held behind this ticket because every picture of the right-hand panel now shows the tab bars.
- 2026-12-21 user: [instruction 9eb1e15645c2] From owner chat, 2026-12-21 11:45 EST. The owner is waiting on this design round and is unhappy it is behind other work: he asked "so what *is* working? i only see a couple but builds are all busy" and, on seeing its place, "so you've buried it at the end of the queue". Two builds he sent back (docket-2tn, docket-xg4.35) are held behind it. Asked: start this design round ahead of the other waiting docket work, on the next free slot, by whatever ordering means you have; if the queue cannot be reordered without him, tell him so through a record he sees rather than leaving it at place 4. Also a finding to file: owner chat filed question docket-q-c083a20844ea7f70 on this ticket at 11:42 and the ticket left the slot queue at once (pickup changed from waiting_for_slot to needs_design, absent from docket capacity waiting). Withdrawing the question at 11:43 put it back at place 4. An open question on a queued ticket should not silently remove it from the queue; owner chat has not filed a ticket for that.
- 2026-12-21 user: [instruction 9eb1e15645c2 seen] read 11:50 EST
- 2026-12-21 user: [instruction 9eb1e15645c2 acting] finding why it left the line and how to order it first
- 2026-12-21 user: 2026-12-21 coordinator t5cg: priority raised 1 -> 0 on the owner instruction 9eb1e15645c2 (start this design round ahead of the other waiting docket work). Brief is filled; it starts on its grant.
- 2026-12-21 user: [instruction 9eb1e15645c2 done] design round started on its grant; priority 0; finding filed as docket-nwi.36
- 2026-12-21 user: 2026-12-21 coordinator t5cg: the owner first picked Expand in place, then reopened docket-q-03f70380469eeb4e and picked Queue and item tabs. The build (t5mf) was redirected before it had built the first pick; brief-r2 Design line updated.
