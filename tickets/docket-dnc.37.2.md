---
id: docket-dnc.37.2
title: "Board filters, a way into capped columns, and a searchable ticket List"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 63, approved by the owner in the window; Board filters, capped-cell links and the List are live."
---

## What to build
Slice 1 of the Split desk direction (concept B, chosen by the owner in docket-q-800823d9c03c891b); common to all three concepts. Owner: "I might want to be able to have a list view for tickets other than the timeline"; "+25 more in the done column which have no way to really introspect on"; "a way to only show the done column on request or if a filter panel button is clicked".

## Acceptance
- [ ] Board hides the Done column until the owner asks (a Show Done control); a Blocked only control narrows the board to blocked work; the choice survives a reload of the repo and is per window, not stored in the repo
- [ ] Every capped cell's "+N more" is a control that opens the List filtered to that epic and column, showing all of them
- [ ] A List view of tickets: every ticket of the selected repo including closed ones, search by words in id and title, filter by status, sort by priority, age or last change; a row opens the drawer
- [ ] List is reachable from the navigation beside Board, Graph and Timeline
- [ ] Empty results say so and offer to clear the filter
- [ ] The owner opens Board, shows Done, follows a "+N more" into the List and finds an old closed ticket by words
