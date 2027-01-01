---
id: docket-uba.17.5
title: "Chat moves to the Projects menu and the bottom bar goes"
type: feature
status: closed
priority: 2
parent: docket-uba.17
blocked_by: ["docket-uba.17.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-31
close_reason: "Merged in PR #741 (3f917e01a)."
---

## For you
The bar along the bottom is gone. Chat is a button on each project in the Projects menu, and the sidebar says how many builds are running.

## Why now
Only List and Graph have the bottom bar, and most of what it holds is going away.

## Touches
- Chat beside Settings and Pin on each project in the Projects menu. It goes to that project's chat, or starts one if there is none.
- A plain line above Projects, such as 2 building. It shows nothing when nothing is building.
- Remove the bottom bar with its coordinator, build limit and check-in controls, and the window code only they use.

## Leaves alone
- The docket commands behind limits and check-ins; the next tickets remove those.
- Coordinator terminals already running.

## How to check
- Chat on a project with a running chat goes to that terminal and does not start a second one.
- Chat on a project without one starts it in that project's main folder.
- If Herdr cannot be reached, Chat says so and the rest of the window still works.
- Start a build and the count goes up; let it finish and it goes down.
- No tab has a bottom bar at any width.

## Risk or cost
Small to medium. After this the window can no longer start a coordinator.

## Visual change
Specified
> yes, we can have the launch chat be a button in the projects menu next to pin, we can just get rid fo build limits entirely since that can just be metered by what's in a 'go' lane, and checkins can go away completely, along w/ the underlying code

## Details
Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.
Picture: projects-menu.png in docs/specs/window-frame.
