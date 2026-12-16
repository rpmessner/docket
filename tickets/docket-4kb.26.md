---
id: docket-4kb.26
title: "Divider between the panes: no highlight on hover or drag, cursor only"
type: task
status: closed
priority: 2
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 256 at c97e4ad; publish gate and regate exited 0; 21 divider tests pass, nothing painted on hover or drag."
---

## For you

Moving the pointer over the divider between the two panes, or dragging it, changes only the cursor to the resize arrows. No bar lights up and no outline stays behind after you let go.

## Why now

You, on 2026-12-16, with a capture of the divider lit as a blue bar while dragging: "not a big fan of the way the center draggable section highlights when you drag it; i think just the cursor change is enough, herdr does not have anything like this".

## Touches

`crates/docket-window/src/divider.rs`: the fill drawn on hover (accent) and while dragging (foreground), and the focus outline that appears after a click.

## Leaves alone

The resize cursor, the drag itself, saved pane widths, and the keyboard path: F6 or Tab onto the divider still shows the focus outline, because without it there is no way to see that arrow keys will move it.

## How to check

Window tests at 1198: hover and drag paint nothing on the divider and the cursor is the column resize cursor; after a pointer drag ends no outline remains; reached by F6 or Tab the outline shows and arrow keys still move it. Before and after captures, hovered and dragging.

## Risk or cost

Small.

## Visual change

Yes

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
