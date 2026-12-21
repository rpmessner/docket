---
id: docket-4kb.14
title: "Rail kit on the top bar: machine and project controls"
type: task
status: closed
priority: 3
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 244 merged into the integration branch at a5f7de3; combined gate on the identical tree f09b09b exited 0; installed and the window relaunched"
---

## For you

The machine buttons, the project buttons and the project picker at the top of the window use the Rail kit: the same button shapes, counts and menus as the rest of the window, with tooltips on anything shown as an icon.

## Why now

On 2026-12-15 you wrote: "see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site", and picked the Rail control kit (docket-q-5461dd04c82bdfda). Pull request 234 applied it to the List, step cards and the pull request card; the inventory in builds/docket-4kb.1/inventory.md lists what is left.

## Touches

The top bar: machine choices and their overflow, Add machine and its form, retry and Refresh; project buttons, counts, the picker's filter, pin, park and bring back.

## Leaves alone

Which machines and projects are listed, their order, and what the counts mean.

## How to check

Before and after captures at 658 and 1198 with long text: every control matches the kit sheet; each icon-only control has a tooltip and a name for the keyboard; actions that change records keep their words; nothing overflows.

## Risk or cost

Many small controls change shape at once; each screen's existing input tests must still pass.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
- 2026-12-15 user: Owner 2026-12-15, with a screenshot of the top bar: "in the header, looks like we have opposing idioms for determining what's selected". On the left the selected machine (Local) is the filled button and the other machine is plain; on the right the other projects (dotfiles, skills) are the filled buttons and the selected project (docket) is plain with a chevron. This ticket must give one idiom for 'selected' across machines and projects (the kit's segmented 'on' state), and make clear that the project with the chevron is the current one and opens the picker.
