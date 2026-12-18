---
id: docket-giy
title: "Inbox folder button cannot be re-selected after Saved or Dismissed"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 332."
---

## For you
On the Inbox tab, the Inbox / Saved / Dismissed folder switch starts on Inbox. Clicking Saved or Dismissed works, but clicking Inbox again does nothing, so the owner cannot get back to the inbox list (owner report, desktop at 89ad014c, feat/docket-dnc.37.3-split-desk). The handler in view/messages.rs mail_filters sets desk.mail.folder like the others. Unconfirmed lead: kit::choice uses the label as its element id, so this button has id "Inbox", the same text as the outer Inbox tab. Reproduce in the window first (diagnosing-bugs).

## How to check
Inbox tab: click Saved, then Inbox: the inbox list and the Inbox button show as selected. Same from Dismissed.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
