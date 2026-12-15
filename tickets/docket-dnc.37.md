---
id: docket-dnc.37
title: "Navigation and views: structure the window around what the owner is doing"
type: epic
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-14
close_reason: "All 28 tickets delivered: split desk with ticket views left and decisions right, List view, project picker with pins and badges for many projects, All projects across both panes, epic map with tiles and focus, Board filters and hidden Done, Timeline, Backlog, browser-style history. Owner chose to close on 2026-12-14 (docket-q-a96c19c06d3d98e0). README updated for All projects and history. Follow-on design critique goes to docket-akf."
---

## Why
Owner, 2026-12-13: "as we start accreting more pages, and when pages can have subpages, our navigation is going to start to buckle under the stress, can we do some design passes on this? -- like I might want to be able to have a list view for tickets other than the timeline; and things with tickets should be grouped, and things with questions should be grouped - the flat hierarchy we have now is kind of limiting in how it reinforces your mental model of the tool; the project selector can probably do with a design pass too, since that could fill up the horizontal space quickly once we get 10-20 projects; plus we have things like +25 more in the done column which have no way to really introspect on; having some kind of way to filter the board too would be nice, like a way to only show the done column on request or if a filter panel button is clicked; I'm not super wedded to any particular implementation detail, I'm more concerned about giving the user more surface area to see what they want at a particular moment; maybe we can start to analyze the workflows and try to support them with our design".

## Problems named
- Flat bottom bar: Board, Graph, Questions, Timeline, Pull requests as equals; no grouping (ticket views together, decision views together), no room for sub-pages
- No plain list view of tickets
- Repo selector is a row of buttons: will not hold 10 to 20 projects
- Board: '+25 more' in Done cannot be opened; no filtering; Done always takes a column
- The structure should teach the model of the tool

## Shape of the work
1. Design pass: workflows from real use, then navigation concepts as mock-ups the owner can open (this epic's first ticket)
2. The owner picks a direction; spec (tight-spec, owner-invoked) and tickets follow
3. Build in slices that each land something usable

## Not decided
Everything about the solution.

## Notes
- 2026-12-13 user: Decision (question docket-q-800823d9c03c891b, 2026-12-13): the owner chose concept C, Project inbox: questions and pull requests in one scroll grouped by project, ticket views behind a Tickets menu. The design build had recommended A. Mock-ups and analysis: builds/docket-dnc.37.1/. Next: spec (tight-spec, owner-invoked), then tickets.
- 2026-12-13 user: Correction, same question, 2026-12-13: the owner reopened it 12 seconds after picking C and then chose B, Split desk: ticket views on the left, decisions (Questions, Pull requests) always visible on the right, accepting a narrower board. B is the direction; the note above is superseded.
- 2026-12-13 user: Decision (question docket-q-e3f31238784e0029, 2026-12-13): for the Graph and Board at 20 epics the owner chose concept C, Map: epics as tiles to compare, click one to focus on it and its blockers. The design build had recommended A. Analysis: notes/2026-12-13-research-graph-at-scale.md.
- 2026-12-13 user: 2026-12-13 owner: another avenue is Omarchy's own tiling, launching docket windows alongside each other; available, not chosen. Coordinator view: keep panes in one window as the default (portable to macOS, one navigation table); consider a pop-out of a reading (ticket, document, pull request) into its own window later, where the compositor's tiling does the layout.
