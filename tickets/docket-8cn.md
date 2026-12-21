---
id: docket-8cn
title: "Approval and answer notices are lost intermittently, and the window can call a live coordinator unreachable"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 376."
---

## For you
On another machine, the window recorded two pull request approvals and one question answer, but the coordinator got no notice for any of them, and the approved pull requests sat unmerged for 2 hours. A later approval did arrive, so the loss is intermittent. Around the same time the window logged 'no reachable coordinator' for a coordinator that was live and labelled. Approval and answer notices log nothing on success, and nothing on failure either (question notices do log notice_failed), so a lost notice leaves no trace.
## Why now
A lost approval notice leaves approved work unmerged until someone looks.
## Touches
The window's delivery of approval and answer notices (wake.rs, question and pull delivery): (1) log every attempt with its outcome, success or failure with the reason, the same as question notices; (2) find why coordinator resolution returns 'no reachable coordinator' for a live, labelled coordinator (reproduce with a live fake coordinator; suspects: a stale terminal list, a remote or space filter, a timing race after a Herdr restart); (3) retry a failed notice, or leave it pending until it's delivered, so approval and answer notices are never dropped.
## Leaves alone
Notice wording; who gets which notice.
## How to check
In a scratch setup with a fake Herdr: approving a pull request and answering a question each log one delivery record; with the coordinator briefly unreachable, the notice is retried and arrives once it's reachable; a live, labelled coordinator is never reported unreachable.
## Risk or cost
Medium: delivery is on the approval path; don't double-send.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
