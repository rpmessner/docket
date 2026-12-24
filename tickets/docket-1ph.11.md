---
id: docket-1ph.11
title: "Chat buttons are offered on a machine whose launcher cannot start an issue chat"
type: bug
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #540 as 998a79b756ecb836dfc3c9f3b13f7e0354778f20"
stage: "end"
---

## For you
The window does not offer "Chat about this" or "Retry chat" on a machine whose coordinator-start cannot start an issue chat. It says once what is out of date and what to install, instead of a button that fails every time with "Chat didn't start. Install or update coordinator-start with issue chat support."

## Why now
Reported 2026-12-21 from an owner chat on the Mac, at the owner's request: on a Pull requests card, "Retry chat" failed with that message. The coordinator-start on that machine has `--chat-agent` and `--chat-model` but nothing for an issue or ticket chat, so the window expected a launcher feature the installed skills did not have. Same family as docket-nwi.35 (a docket release reaching a machine before the things it calls understand it), seen from the window.

## Touches
How the window learns whether the launcher supports issue chat (a capability check, once, not a failed launch per click), and what the chat buttons on question, step and pull request cards show when it doesn't.

## Leaves alone
The launcher itself, which lives in the skills repo; what a chat does once started.

## How to check
With a fake coordinator-start that lacks issue chat: no card offers Chat about this or Retry chat as a working button; one notice names what to update. With one that supports it: the buttons work as today. Settled by the design round: where the notice shows and what the cards show in place of the button, at 1198 and 658.

## Risk or cost
Small. The capability check must not start anything, and must not run on every refresh.

## Visual change
Yes
