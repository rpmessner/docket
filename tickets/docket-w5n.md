---
id: docket-w5n
title: "Mac: a two-finger right-click on a List row sometimes closes its menu straight away"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #532 as 840f4ec3a1adc76c2543981064cfdc6dab726cfd"
stage: "end"
---

## For you
On the Mac, a two-finger click on a ticket row opens the right-click menu and it stays open until you choose something or click away, wherever on the row you clicked.

## How to check
On work_mac, in the List view, two-finger click twenty times at different spots along several rows, including the right-hand end near the Age and Changed column and the bottom rows of the window. The menu stays open every time. A real two-finger scroll outside an open menu still closes it. Linux right-click is unchanged.

## Visual change
No

## Details
Reported from owner chat, 2026-12-21 about 12:17 EST, with a capture of the List view on the Mac showing skills tickets (rows with id, epic, P2, Age and Changed columns); the capture is not kept in the repo. He first sent a capture of a different app by mistake.

Lead, not verified: `menu_scroll` in `crates/docket-window/src/menu/popup.rs` dismisses an open menu on any scroll event whose position is outside the menu. A two-finger click on a trackpad can deliver a small scroll just after the press, and whether the pointer is inside the menu at that moment depends on where the menu was placed relative to the click (it is moved when it would run off the window edge). That would match "depending on where exactly you click". Reproduce on the Mac and read the event order before fixing; if this is the cause, ignore scrolls with a negligible delta, or for a moment after opening.

## Notes
- 2026-12-22 user: [instruction 137ad0d1cbb1] Owner (2026-12-22, owner-chat) asked what happened to this ticket; the window shows it Stalled, "No coordinator handoff recorded". Pickup is turn_ended: the build finished its turn about 18 hours ago and no coordinator step followed (it was not one of the builds stopped or resumed for the 2026-12-21 pause, so the pause gives no reason to leave it). Terminal t65m is live, pi done. Last record: gate fail at 2026-12-22T00:09Z (builds/docket-w5n/gate-fail-1.log). Read the terminal and report, then send the fix round or review it.
- 2026-12-22 user: [instruction 137ad0d1cbb1 acting] coordinator t5cg reading t65m and the gate failure
- 2026-12-22 user: [instruction 137ad0d1cbb1 done] report-r2 at a88634b7 reviewed and accepted; queued for publish
