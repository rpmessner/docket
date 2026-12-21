---
id: docket-v2q.5
title: "Far tab: visual approvals show image links instead of Local's pictures, picker and viewer"
type: bug
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: ["docket-vbl"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 305."
---

## For you
On another machine's tab, visual approvals look and work like they do on Local: design questions show their named options as pictures side by side, with before and after, and you pick one there, open it in the viewer or compare view, and steps and pull requests show their images inline. No lists of image links. Found by the owner on my_mac on 2026-12-17, looking at the desktop's docket.

Code read on the working branch at 82313335: Local draws approval images in questions/design/view.rs and its grid, steps/rich.rs, evidence.rs, and the viewer with compare (viewer.rs, viewer/compare.rs). On the far tab, images are drawn only on pull request cards (machines/view/pull_cards.rs, using the far image transport ImageRequest/ImageReply). Far design questions, steps and evidence don't use those views, so their images show as links.

## How to check
With a fake far machine holding a design question (two options, before and after per change), a step with images and a pull request with captures: capture Local and the far tab at 658 and 1198. The far captures match Local's except for the machine label row. Picking an option on the far tab records the answer on the far machine. Opening an image opens the same viewer and compare view as Local. Images that fail to load show the same placeholder and reason as on Local, not a raw URL. Then the owner answers a design question from my_mac.

## Visual change
Specified
> there' s a lot of visual gaps between the remote & local visual approval, lots of links to images & whatnot, i'd like for them to be a lot closer & seamless
