---
id: docket-dnc.37.23
title: "Pull request card: send a failing or conflicting pull request back for a fix"
type: feature
status: closed
priority: 1
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Failing and conflicting pull request rows get Send back for a fix: local record per URL and head, one-line notice to the coordinator through the approval delivery path, Sent back receipt, button returns on a new failing head; docket pull sent-back lists them; never an approval; rendered tests and gate pass."
---

Owner, 2026-12-13: 'when a PR card has its associated PR fail a ci check, we should get a button to send it back for a fix; same with merge conflicts.' Today such a row shows 'Checks failed' or 'Resolve conflicts', has no Approve button, and offers nothing to do: the owner has to tell a coordinator in chat.

## Acceptance
- [ ] A row whose status is Failing or Conflicts has a main button 'Send back for a fix'. Pending, Draft and Mergeable rows do not.
- [ ] Clicking it tells the repo's coordinator (same delivery path and receipts as Approve: telling, sent to <name>, not delivered, no coordinator to tell) with one line a coordinator can act on: repo, pull request number and URL, the reason (the failing check names, or 'conflicts with <base>'), and the head commit it was sent back at.
- [ ] The send-back is a docket record, like an approval, so it survives a restart and other tools can read it: say where it lives and add it to the command line (list and show at least; the hook that guards merges must still see only approvals as approvals).
- [ ] The row then reads 'Sent back' with when and to whom, and the button is gone. When the pull request's head commit changes and it is still failing or conflicting, the button returns. When it becomes mergeable, the row is a normal Approve row and the old send-back is history.
- [ ] Sending back never approves, merges, comments on GitHub or changes the pull request.
- [ ] State table for the row (Mergeable, Pending, Draft, Failing, Conflicts, SentBack, Approved) with the SendBack event and the head-moved guard; rendered tests with real clicks and a recording coordinator; captures at 658 and 1198; README and spec decision.
