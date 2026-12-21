---
id: docket-lqi.14
title: "macOS M: swipe through history"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.13"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-17
close_reason: "Merged as pull request 298 after the owner's Approve; installed and relaunched on the desktop at 4f201419."
---

M11. Trace system gesture delivery first. Check one travel, cancellation, the disabled setting, Graph conflicts and no action replay.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-15 user: Part 1 merged (pull request 228): trace and tests. The swipe translation waits for the owner's trackpad trace.
- 2026-12-16 user: Second swipe trace merged as pull request 271 at 8cc5b27; the translation waits for the owner's detailed trace.
- 2026-12-16 user: Paired swipe trace merged as pull request 274; the translation waits for the owner's paired trace.
- 2026-12-16 user: 2026-12-17 owner: the swipe trace steps are janky and unclear ('you keep making me do this swipe test bullshit ... i dont really even know what's supposed to be happening'). No more trace steps. Build Back and Forward on AppKit's own swipe tracker (trackSwipeEvent), which decides page, cancel and direction itself; the only owner check is swiping in the real app.
- 2026-12-16 user: Merged as pull request 282 at baa7f164, after GitHub's full macOS run passed on its head. Only the feel on a real trackpad is left.
- 2026-12-16 user: [instruction 810155aa76a5] Owner (owner-chat, 2026-12-16): "for these questions about the trackpad, the options for swipe between pages are \"off\" \" Scroll L/R w/ two fingers, swipe w/ three fingers, swipe w/ two or three, I prefer swipe w/ three, so we'll work around that". Target: docket-lqi.14 (current build t2dj and anything after it). Change: his Swipe between pages setting is 'Swipe with three fingers', so his real check uses three fingers, and the build must work in that mode. The merged design (PR 282) starts trackSwipeEvent only when NSEvent.isSwipeTrackingFromScrollEventsEnabled, which as far as I know is true only for the two-finger modes, so under his setting that path likely never runs. Three-finger page swipes arrive as swipeWithEvent:, which GPUI turns into a Back/Forward mouse down on Ended (gpui_platform_macos events.rs:224-231, per builds/docket-lqi.14/report.md). Constraints: support all four settings (off: nothing; two-finger: tracker; three-finger: one travel per swipeWithEvent, no double travel; two or three: both, never twice for one gesture); verify that the three-finger path really navigates once, and say so in the report; no new trace steps for the owner; his only check stays a real swipe in the app, with three fingers.
- 2026-12-16 user: [instruction 38f01b869bb1] Follow-up to 810155aa76a5. Owner (owner-chat, 2026-12-16): "I can already use two fingers to scroll through the hidden tabs, i dont' wanna break that". Constraint: two-finger horizontal scrolling over the top bar's overflowing tabs (and any other horizontally scrolling strip) must keep scrolling exactly as now and never travel history, in every Swipe between pages setting. This is why he chose three fingers for page swipes. Add a test that a horizontal two-finger scroll over the tab strip scrolls it and travels zero times.
