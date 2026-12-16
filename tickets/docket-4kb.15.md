---
id: docket-4kb.15
title: "Rail kit on the footer: coordinator, build limit and status"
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
close_reason: "Pull request 245 merged into the integration branch at 289473d; combined gate on the identical tree cebb351 exited 0; installed and the window relaunched"
---

## For you

The footer's coordinator picker, its focus, start, resume and send-again actions, the build-limit menu and its steppers use the Rail kit.

## Why now

On 2026-12-15 you wrote: "see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site", and picked the Rail control kit (docket-q-5461dd04c82bdfda). Pull request 234 applied it to the List, step cards and the pull request card; the inventory in builds/docket-4kb.1/inventory.md lists what is left.

## Touches

The footer row at both widths.

## Leaves alone

What the footer reports and what each action does.

## How to check

Before and after captures at 658 and 1198 with long text: every control matches the kit sheet; each icon-only control has a tooltip and a name for the keyboard; actions that change records keep their words; nothing overflows.

## Risk or cost

Many small controls change shape at once; each screen's existing input tests must still pass.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
