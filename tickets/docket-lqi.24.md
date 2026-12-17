---
id: docket-lqi.24
title: "Mac runner: 21 window tests fail (divider, dock, footer, rail, colours, menu, timeline, one wake test)"
type: bug
status: closed
priority: 3
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 272 at 7bf3993; GitHub's full macOS run passed with no failures (21 before); Linux gate passed on the current base."
---

## For you

Make the window tests pass on GitHub's macOS runner again. On 2026-12-17 the full macOS run (https://github.com/rpmessner/docket/actions/runs/49947670288, at 27ec10b, whose change was tests in the journal only) passed 571 window tests and failed 21 that the change could not reach: the divider (6), the dock (4), the footer (2), the rail (4), the design card colours, the menu ellipsis, two Timeline layout tests, and `wake::filing_terminal_resumes_during_send` (added in pull request 264). These were added or changed on Linux since the last full Mac pass (docket-lqi.23). Nothing on the Mac depends on them today, but every Mac slice's run will show these failures until they are fixed.

## How to check

The full macOS run (`gh workflow run macos.yml --ref BRANCH -f full=true`) passes the window tests step. For each failure, the report says whether it was a test assuming Linux rendering or timing, or a real difference on the Mac, and fixes the test or the code accordingly; no test is skipped on the Mac without the owner's say.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
- 2026-12-16 user: 2026-12-17: the Dock launch branch's run 49948293427 failed 20 of the same 21; design_card_at_both_widths passed there, so that one may be flaky rather than a Mac difference.
