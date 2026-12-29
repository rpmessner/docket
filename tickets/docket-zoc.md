---
id: docket-zoc
title: "Audit heavy GitHub use in unpinned projects and file tickets for the fixes"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-ism
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #603: GitHub use audit; fixes filed as docket-s24 and its tickets"
stage: "end"
---

## For you
You get a ranked list of what the unpinned projects in docket cost on GitHub, and a ticket for each one worth cutting, so the heavy ones can be worked off.

## Why now
On 2026-12-25 GitHub refused every GraphQL request for the owner's account, which stopped docket reading pull request #600 and disabled its Approve button. All windows, coordinators and `gh` share that one account.

## Touches
- Read-only audit of every project registered in docket that is not pinned
- Calls to GitHub made for those projects: docket window refreshes, coordinator and dispatch scripts, any other scheduled job or script
- Their GitHub Actions workflows: triggers, schedules, run counts, minutes, and calls to the GitHub API
- New tickets for the heavy ones found

## Leaves alone
- Pinned projects, except as a baseline for comparison
- Workflows, settings and polling themselves: changes go in the follow-up tickets
- Anything on work_mac

## How to check
The report names every unpinned project, with measured GraphQL and REST use per hour where it can be measured and Actions runs and minutes for the last 30 days. It ranks them, says which are heavy and why, and links one ticket for each fix. Anything not measured is listed as not measured.

## Risk or cost
The audit spends some quota on the same account. Use REST, keep calls few, and stop if REST is refused too.

## Visual change
No

## Details
- The owner's words "heavy github actions" may mean GitHub Actions workflows or heavy GitHub calls in general, so the audit covers both.
- The owner also asked for the resulting tickets to be worked off. File them under an epic if there are several.
- Observed 2026-12-25, 12:34 to 12:39 EST: GraphQL answered "API rate limit already exceeded" even for a bare `viewer` query, while `gh api rate_limit` reported 3,819 then 3,675 of 5,000 points left. REST worked throughout. The cause of that mismatch is unknown.
- Points used rose from 1,181 to 1,325 in those five minutes, a few of them from this chat's checks. The callers were not identified.
- The window's refresh period is 60 seconds per repo (`PERIOD` in `crates/docket-window/src/pulls/refresh.rs`). Earlier rate-limit work: docket-jy1, docket-x44, docket-nwi.62.

## Notes
- 2026-12-25 docket: Backlog: Created without an approved epic
