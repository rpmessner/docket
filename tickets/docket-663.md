---
id: docket-663
title: "Mac: core, CLI and window tests fail on the work branch at 9d4c274f"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 474."
stage: "end"
---

## For you
docket's full test run passes on the Mac as it does on Linux, so a Mac check of a pull request reports only that pull request's own problems.

## Why now
The work_mac Mac check of #452 (request mac-452-890dabb0) found failures that also fail 2 of 2 at the base 9d4c274f, so they're already on the integration branch, not from #452:
- core: jev records_outlive_the_go_mark_at_close: 'clean: Invalid ... Run check --clean-closed in the main checkout.' (jev.rs:311)
- CLI: read command_line_contracts, commands.py test_capacity_counts_distinct_builds_and_applies_both_limits: FileExistsError on the TMPDIR docket folder (commands.py:900)
- window, 4 of 908: chat::issue_chat; pairing::pairing_button_collapses_only_when_projects_overflow (41 px vs 36 px); topbar::arrows_traverse_pinned_all_projects_tab (skyline vs herald); topbar::hidden_tabs_open_from_more ('+2 more need you' where '+1' was expected).

## Touches
Those tests and whatever macOS difference they hit (TMPDIR layout, font metrics, ordering).

## Leaves alone
What the tests check: fix the Mac difference, don't loosen assertions.

## How to check
check.sh --full on work_mac at the fix's head passes every step, run by the work_mac docket session with made-up data.

## Risk or cost
Small each; needs a Mac run to confirm.

## Visual change
No

## Notes
- 2026-12-20 docket: Backlog: Created without an approved epic
