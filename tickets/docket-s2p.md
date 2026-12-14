---
id: docket-s2p
title: "A new ticket that needs a decision is invisible: it lands in Backlog and the Go tab never shows it"
type: bug
status: closed
priority: 2
parent: docket-akf
blocked_by: []
related: []
supersedes: []
discovered_from: docket-dnc.45
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Go tab leads with New, needs your decision: Approve and Keep in Backlog act directly, badges count new tickets, one notice per batch; new is derived from no approval, no owner keep record and no dated park note; gate exits 0 on the integration tip. Open: owner trial on his real window after install."
---

## What happens
Owner, 2026-12-14, after the coordinator filed a ticket and said it needed his approval: "if you filed a ticket why don't I see anything in go". Since docket-dnc.45 a new ticket with no approved epic above it starts in Backlog. The Go tab lists only approved work and legacy unmarked tickets, and its badge counts only the latter, so it can never light up for a new ticket. The new ticket sits in the Backlog tab, oldest first, mixed with tickets the owner parked on purpose. Nothing tells the owner a decision is waiting; nine such tickets accumulated in one day.

## What to build
- Tell apart, inside Backlog, a ticket that was never decided (new) from one the owner parked. Record who put it there and when; a ticket filed by an agent and not yet looked at is "new".
- The Go tab leads with "New, needs your decision": each new ticket with its one-line reason, and the two actions (approve it, or keep it in Backlog, which marks it as decided). The Go badge and the project badge count these.
- The Backlog tab shows only what the owner has parked or deliberately kept.
- A notice when new tickets arrive, like questions get.
- No third state returns: a new ticket is still in Backlog for every other purpose (not buildable, not in the queue).

## Acceptance
- [ ] A ticket filed without an approved epic appears on the Go tab under New and counts in the badge; rendered tests at 658 and 1198
- [ ] Approving it or keeping it parked removes it from New; tested
- [ ] Existing Backlog tickets filed by agents and never decided are treated as new after upgrade
- [ ] Spec decision added; README updated

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: 2026-12-14 owner, on being sent an owner step to approve an epic: "if you want me to approve something, is that not a question, not a step for me? seems like yet another gap". He is right. Approving work is a decision, but a question answer cannot set Go (only the Mark go action does, and agents may not), so the coordinator had to use a step that tells him where to click. Requirement added: a request to approve a ticket is one decision item with the other decisions, showing the ticket and why, with Approve and Keep in Backlog buttons that act directly. No step, no separate question, no hunting in another tab. Agents request it with one command; they still cannot grant it.
