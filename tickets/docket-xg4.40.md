---
id: docket-xg4.40
title: "Revision mismatch dot sits on the last machine tab instead of the Local tab"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-21
close_reason: "Merged as pull request 501: the revision dot sits whole on the Local tab when remote machines are listed, per the owner pick Dot over Local; gate exit 0 at bd9e0df3."
stage: "end"
---

## For you
The small revision-mismatch dot sits fully visible in the top-right corner of the Local tab again, instead of half hidden above whichever remote machine tab is last.

## How to check
With a revision mismatch and at least one remote machine listed, the 8px dot is drawn whole in the Local tab top-right corner, above the tab, and clicking it opens the revision card. With no remote machines it is unchanged. Cause: revision_marker is positioned absolute, right 9px, on the group that local_machine returns (crates/docket-window/src/machines/view.rs:257), and machine_bar then appends the remote tabs to that same group, so the anchor moves to the right edge of the last remote tab and the tabs paint over it. Owner screenshot 2026-12-20 shows it half covered above my_mac.

## Visual change
Yes
