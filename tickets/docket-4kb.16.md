---
id: docket-4kb.16
title: "Rail kit on Questions, Answered and design review"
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
close_reason: "Pull request 242 merged into the integration branch at 1ac434d; combined gate on the identical tree 7993c18 exited 0; installed and the window relaunched"
---

## For you

Question cards, answered cards and the design review screen use the Rail kit for options, the recommendation, evidence links, the editor's actions, Before and After, option paging and Pick option.

## Why now

On 2026-12-15 you wrote: "see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site", and picked the Rail control kit (docket-q-5461dd04c82bdfda). Pull request 234 applied it to the List, step cards and the pull request card; the inventory in builds/docket-4kb.1/inventory.md lists what is left.

## Touches

Decisions: Questions and Answered tabs, and the design review viewer.

## Leaves alone

What an answer records, and the two-line titles from docket-4kb.7.

## How to check

Before and after captures at 658 and 1198 with long text: every control matches the kit sheet; each icon-only control has a tooltip and a name for the keyboard; actions that change records keep their words; nothing overflows.

## Risk or cost

Many small controls change shape at once; each screen's existing input tests must still pass.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
