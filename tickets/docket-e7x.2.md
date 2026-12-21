---
id: docket-e7x.2
title: "Mac updater can't check in: enrollment doesn't pin the desktop, and launchd can't find hc"
type: bug
status: closed
priority: 1
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 478."
stage: "end"
---

## For you
After you enroll a Mac and install its updater, it checks in with this desktop and the window counts it, with no hand edits.

## Why now
work_mac's updater (LaunchAgent at c865008e, installed 2026-12-20) rejects every poll with 'invalid pinned desktop': its enrollment.json has no desktop {name, id} and no alias, and nothing in the supported enroll path asks for them. Behind that, the LaunchAgent runs with launchd's default PATH and no --hc, so it can't find hc (in ~/.local/bin), and every poll would then be 'offline'. Read-only findings in the notes on docket-e7x.

## Touches
The supported enrollment path: pin the desktop's Herdr name and id, and the machine alias, at enroll time (from hc machine ls, confirmed by the owner). The LaunchAgent plist: pass an absolute --hc, or set PATH, found at install time. A clear status when either is missing, rather than 'rejected'.

## Leaves alone
Receipt verification rules, the check-in format, and anything on work_mac: the owner re-enrolls and reinstalls through an owner step.

## How to check
With made-up data on the Mac check script: enroll from scratch records desktop and alias; the installed plist runs the poller with launchd's default PATH and still finds hc; a fake desktop returns a receipt and the check-in is accepted. An enrollment without a desktop reports that plainly. Then the owner step on work_mac, and the desktop's footer counts the Mac.

## Risk or cost
Medium: touches enrollment, which is the updater's trust anchor.

## Visual change
No
