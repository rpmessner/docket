---
id: docket-5de
title: "Mac top bar: clipped request button, off-centre selected chip, Answered count spacing"
type: bug
status: open
priority: 1
parent: docket-xg4
blocked_by: ["docket-6wr"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: null
close_reason: null
stage: "merge-approval"
---

## For you
Owner capture from work_mac (2026-12-18 14:29 local, top of the window, Pull requests tab open; not kept in the repo), at or after 41af53d4 (PR #358 shared styles):
1. The top bar cuts off its first request button: "New lookout" shows as "ew lookout", with its left border missing. It's clipped mid-glyph at a hard edge, not ellipsized. The bar overflows instead of fitting or wrapping.
2. In the selected project chip (a work project), the badge and label sit about 2 px higher than in the unselected chips (skills, dotfiles). The selected chip's bottom accent line takes space inside the same height, so the content isn't vertically centred.
3. "Answered  (75)": a double space before the count, and the count is in parentheses where other tabs and earlier builds used other formats (F19 in the Neon critique asked for one count style).
Possibly the same root cause as docket-web (Board cards clipping after #358). Compare 41af53d4 with 4b7b2769 at the same width.

## How to check
At the owner's work_mac window width, and at a narrower one: every top-bar button shows its full label (or the bar collapses buttons into a menu), the selected chip's badge and label line up with the unselected chips to the pixel, and the Answered tab reads with the same count style as the other counts. Before and after captures at the same width on work_mac.

## Visual change
Yes
