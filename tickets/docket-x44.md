---
id: docket-x44
title: "Pull requests: a rate-limit answer must not freeze the tab until the hourly reset"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-jy1"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 324; desktop installed 89ad014c."
---

## For you
A GitHub rate-limit answer no longer freezes the Pull requests tab until the hourly reset. Seen 2026-12-17 at 14:20 local on the desktop: the tab said "Stale · GitHub rate limit reached. Pull requests refresh again at 14:27" and kept showing PR 314 after it closed at 14:06, while GitHub reported 3,190 of 5,000 GraphQL points left and the window's exact `gh pr list` query succeeded when run by hand. Whatever tripped it (a short-burst secondary limit, or another error read as the rate limit), the tab waited out the whole hour and design checks on every card showed "pull request data is stale".

After the fix:
- A rate-limit answer backs off briefly (GitHub's Retry-After when it sends one, otherwise about a minute, growing on repeats) and tries again by itself, instead of waiting for the hourly reset; it waits for the reset only while GitHub really reports no points left.
- Refresh always makes one real attempt, even during a back-off.
- The notice is shown only when GitHub's answer is actually a rate limit.
- Actions docket itself saw finish (a merge or close done through docket or a coordinator) update the list without waiting for GitHub.

## How to check
With `gh` stubbed: a secondary-limit answer with Retry-After 30 retries after about 30 seconds and the list updates; a primary limit with points left retries within a couple of minutes; a primary limit at zero points waits for the reset; Refresh during any back-off sends one request; an ordinary failure still shows the offline message, not the rate-limit one. On the desktop, the next time the notice appears the list recovers within a few minutes while GitHub has points left.

## Visual change
No

## Notes
- 2026-12-17 user: [instruction 244ad146b0cc] Owner (owner-chat, 2026-12-17 14:20 local), on the Pull requests tab frozen by a rate-limit notice until 14:27 while GitHub still had 3,190 GraphQL points: "i dont want that to block us". Filed as docket-x44 with Go; take it ahead of other queued window work, since every pull request card shows "pull request data is stale" while it lasts.
