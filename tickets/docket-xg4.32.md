---
id: docket-xg4.32
title: "Scroll edge cue test fails on macOS: fitting Questions list shows a bottom handle"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: docket-xg4.5
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 356; Mac check running on work_mac."
---

## For you
The full Mac check passes again. Today input_tests::scroll_cue::overflowing_list_shows_bottom_handle_and_fitting_questions_shows_none fails on macOS every time (3 of 3, run alone too): 'fitting Questions (Dark) unexpectedly shows bottom handle at Bounds { origin: (784px, 98px), size: 407px x 565px }' at scroll_cue.rs:455. It passes on Linux. Found by the work_mac check at a8b2132e (docket-ad1); it comes from docket-xg4.5's commits.
## Why now
A deterministic Mac test failure on the integration branch blocks every full Mac check, and may mean the cue shows on Mac when nothing overflows.
## Touches
Whichever is wrong: the cue's overflow test (for example a rounding threshold against Mac font metrics) or the test fixture's assumption that Questions fits.
## Leaves alone
The cue's look (Edge cue was picked); Linux behaviour.
## How to check
On work_mac at the fix's head: scripts/mac/check.sh --full passes, including that test; on Linux the gate still passes.
## Risk or cost
Small; Mac-only diagnosis needs the work_mac session.
## Visual change
No
