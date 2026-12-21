---
id: docket-79v.2
title: "Your own requests start approved: a ticket filed from your message, with your words quoted"
type: feature
status: closed
priority: 2
parent: docket-79v
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 262 at 078c0b9 and installed; gate exited 0; every other write path refused in scratch tests; guard dot-hew live on this machine."
---

## For you

When you ask for something in the session you are typing into, the ticket the coordinator files starts approved and work begins without a second click. Work approvals shows it in its own group, with your quoted message and Undo.

## Why now

You chose this cut on 2026-12-16 in question docket-q-b7a29bbe65677737 (the process check, docket-79v). Hover reflow, the Graph menu, the divider and the Timeline Tab fix were each your own request that you then had to approve. The dotfiles coordinator objected to a wide version; you chose the narrow one: only the session you typed into, your message quoted.

## Touches

A new recorded way to file a ticket with a quoted owner request; the approval record and its history; Work approvals (a group for these, Undo); `docket ready --go --json`. A short spec comes first, agreed with the dotfiles coordinator, whose guard is what stops agents approving work.

## Leaves alone

Agents still cannot approve any other ticket. Tickets filed on another agent's request, or found by a build, still need your go-ahead. Pull request Approve is unchanged.

## How to check

A ticket filed with a quoted request is picked up at once and listed under the new group with the quote; Undo parks it and stops pickup; filing without a quote, or from a build session, is refused; the record shows who filed it and when.

## Risk or cost

This loosens the rule that agents never mark work approved. The check that remains is your Approve on the pull request, and the group in Work approvals where you can see and undo every such ticket.

## Visual change

Yes

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
- 2026-12-16 user: From the dotfiles coordinator, 2026-12-16. Refused shapes: (a) any agent-runnable command or flag that sets Go directly; (b) Go derived from ticket text an agent can write or later edit: the quote is immutable and written once at creation; (c) a new top-level key in guard paths without telling dotfiles first (strict eight-key check). Enforceable shape: one creation-time form (for example docket new --owner-request with the quoted message) that the guard allows only for a live role=owner-chat session in its own main checkout; refused for coordinators, builds and unknown identity; the window shows the quote with one-click undo and marks the Go as from your message, not owner. It trusts the chat session to quote honestly. Depends on the owner-chat role existing (skills sk-rep).
- 2026-12-16 user: 2026-12-16: do not merge until the dotfiles coordinator confirms dot-hew is live (the guard refusing --owner-request for every session except a live owner-chat session). Today's guard lets the flag through for everyone. Skills asked to check go.by consumers for the new value owner_request.
- 2026-12-16 user: 2026-12-16: dot-hew is live on this machine (dotfiles pull request 98): the guard refuses --owner-request for every session except a live owner-chat session in its own main checkout; 30 of 30 probe forms refused. Merge condition met for this machine. Limits from the dotfiles coordinator: (1) the Mac's guard is current only after dotfiles is pulled there, so the new docket is not installed on the Mac before that; (2) a flag held in a variable set by an earlier separate command is not seen by the guard; (3) the allowed path is tested with a stand-in only; tell dotfiles when the first real one is filed so it can confirm go.by shows owner_request.
- 2026-12-16 user: 2026-12-16: hold the merge until skills sk-hgk is merged: go-state.py has a closed set of pickup values and raises on an unknown one, so waiting_for_undo would make every coordinator's turn-end check fail in this repo. Publish also waits for sk-rsv (skills pull request 134).
- 2026-12-16 user: 2026-12-16: head 4704377 merges tip de5541a, gate 0. pr.md and evidence/manifest.json are written; publish as soon as skills sk-hgk is merged.
- 2026-12-16 user: The proposal the owner read (formerly builds/docket-79v.2/spec.md) is now the second half of builds/docket-79v.2/plan.md: docket's document layout has no spec kind and the commit check refused it. The built rules are in docs/specs/work-approval.md, section Started from your message.
