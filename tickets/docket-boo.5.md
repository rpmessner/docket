---
id: docket-boo.5
title: "Home's lanes: stuck, building, finishing, on deck, blocked"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.2","docket-boo.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #663: Home with Stuck above four card lanes, on the shared ticket-state reading"
---

## For you
The top of Home, for one project or all of them. You can open it and try it while the Board is still the first tab.

## Why now
This is the part that answers what's building, what's on deck and what's blocked.

## Touches
- A new page in the window, opened by a command for now

## Leaves alone
- The Board and the other tabs
- The Decisions tabs: Home only links to them

## How to check
Open Home for all projects on a busy day. Without scrolling in a normal window, you can see what is stuck, building, finishing, on deck and blocked.

## Risk or cost
A large new page. You pick from pictures before it is built, starting from layout B.

## Visual change
Yes

## Details
Decisions 10 to 20, 30 and 31, and the matching rows under "What the page says".

**Consumes:** the command's page data and the list of causes.

- [ ] Large, normal and narrow windows as in the mockup; at least five tickets per lane, more in a taller window, and "Show N more"
- [ ] States with the spec's words: first read, nothing building, nothing finishing, nothing on deck with its reason and link, nothing blocked, no tickets, Herdr not answering, GitHub not answering, one project unreadable
- [ ] Until the start order is read, On deck says so and gives no places
- [ ] A row under Waiting for you opens that question, step or pull request
- [ ] A build's terminal opens from its card, and only when it is live
- [ ] A ticket number shows whole or not at all; Copy number works
- [ ] No time in stage, round or test state is guessed (decision 36)
- [ ] Everything works by keyboard
- [ ] Pictures compared with the mockup, dark and light

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-28 user: [instruction d858246cf42e] From owner-chat, 2026-12-28. The owner asked why nothing is running. Your list says docket-boo.4, docket-boo.5, docket-euh.2, docket-euh.3 and docket-8xg.2 are waiting for a build slot, but docket capacity shows 15 of 15 free, nothing waiting and nothing granted, and docket stalled says nothing is working on them. They are not in the queue, so no grant will come. All five have the owner's pick and a worktree. Run docket slot ask <id> after_pick for each, check that docket capacity lists them, and start each one as its grant arrives, under the new guide. If the ask is refused, say why in your reply to t8dq and fix that cause; don't wait. Check capacity whenever you write 'waiting for a slot'.
- 2026-12-28 user: [instruction d858246cf42e acting] asking after_pick slots for boo.4, boo.5, euh.2, euh.3, 8xg.2
- 2026-12-28 user: [instruction d858246cf42e done] asked after_pick for boo.4, boo.5, euh.2, euh.3, 8xg.2; all granted and started (t1099, t109b, t109c, t109d, t109f)
