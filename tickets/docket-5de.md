---
id: docket-5de
title: "Mac top bar: clipped request button, off-centre selected chip, Answered count spacing"
type: bug
status: closed
priority: 1
parent: docket-xg4
blocked_by: ["docket-6wr"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-21
close_reason: "PR #491 merged at 5577bb76 and installed. Owner marked the work_mac check done (docket-s-410fba297f3150c5) at 11:02 with the Mac window running 87e8c8a9 since 11:00 (reported by the work_mac checks session): repo requests are one menu button, no clipped label. Not seen by an agent: none runs on work_mac."
stage: "end"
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

## Notes
- 2026-12-21 user: Merged in #491 and installed here; never looked at on a Mac, where the clipped button was reported
- 2026-12-21 user: [instruction 39114c45421b] From owner chat, 2026-12-21 11:40 EST. Owner: "we lost our copy buttons in the your steps cards, or at least agents aren't posting them that way". Read of the records: the window still draws Copy for a step's copy field and for each action's run (steps.rs copy_line), but none of the 10 docket steps filed today carries a copy or a run, and no docket step has used --copy since 2026-12-17. Two cases from today to correct in how you file steps: (1) docket-s-410fba297f3150c5 and docket-s-e0637aaff6630f16 both begin "On work_mac with docket updated" and have no actions at all; the owner did not know how to update the Mac and it could not update itself (docket-e7x.3). A precondition he has to carry out is an action of its own with its command. (2) The 00:21 step put the prompt to paste in a note instead of a copy field. Asked: when a step needs him to type, paste or run anything, put it in --copy (this machine) or one --run per --action (another machine), never in the instruction sentence or a note; a step with nothing to run is fine without them. No change to any open record is asked; this is for steps you file from now on.
- 2026-12-21 user: [instruction 39114c45421b seen] read 11:45 EST
- 2026-12-21 user: [instruction 39114c45421b acting] filing the check as docket-raf
- 2026-12-21 user: [instruction 39114c45421b done] check filed as docket-raf; from now on a precondition is its own --action with --run or --copy
