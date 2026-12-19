---
id: docket-iw7
title: "Chat about this reports 'Could not focus the chat' when the chat did start"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 373."
---

## For you
"Chat about this" on dotfiles PR #108 (dot-n2g) showed "Could not focus the chat. Open Herdr and try again." while Herdr was open on the desktop. The owner saw the same kind of failure on work_mac. The chat itself did start: terminal t2v0 "dotfiles-chat-dot-n2g" (role=issue-chat, herdr.space=dotfiles) has been live since 13:32. Running the same `herdr-app do agent.focus --terminal t2v0` by hand later succeeds (exit 0). A terminal Herdr doesn't have gives exit 1 with "no running terminal". The window calls focus once, right after coordinator-start returns, with a 5 s limit and no retry (issue_chat.rs `focus`).

Leading hypothesis, not yet reproduced: a race. A freshly launched chat isn't in the Herdr window yet when focus runs, so focus fails, and the button stays on "Retry chat" with the error even though the chat exists. Reproduce first: from a coordinator (owner-chat can't hc run), start a labelled terminal and call agent.focus immediately, then after 1 s. Also check the work_mac case, which may differ.

## How to check
Press "Chat about this" on an open ticket with no chat yet: the chat opens and gets focus with no error, 10 times in a row, on Linux and on work_mac. Pressing it again with the chat already open just focuses it. A window test covers a focus that fails at first and then succeeds.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
