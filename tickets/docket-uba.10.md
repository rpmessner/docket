---
id: docket-uba.10
title: "Foreman hears every answer, and coordinators stop getting its messages"
type: feature
status: closed
priority: 0
parent: docket-uba
blocked_by: []
related: ["fm-2hj"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-30
close_reason: "Merged in #710"
---

## For you
When you set a question aside or send a pull request back, foreman finds out and the build carries on. Coordinators get no messages about builds foreman is running.

## Why now
Foreman replaces the coordinators first. Its second trial (fm-2hj notes, 2026-12-29) locked up on both of these, and coordinators still got its messages.

## Touches
- `connect/actions.rs`: a set-aside question answers the run with the existing `unanswered` outcome, with text saying the owner set it aside. Today `SetAside` returns nothing and the run waits for good.
- A merge ask whose pull request is sent back, by the owner or by docket itself, answers with `unanswered` and the reason and comments as text. Today foreman hears nothing.
- Wording the owner settled in a text answer on the ticket counts as its Design approval, so docket doesn't send the pull request back for a missing one.
- While foreman is connected or has an open run on a ticket, coordinators get no slot grant, question-answered, approved or sent-back notice for its work.
- The recorded conversations and `docs/specs/foreman.md` cover each case.

## Leaves alone
The six messages: no seventh one. Exact-commit merge approval. Notices for builds a coordinator runs. The board's look.

## How to check
- In a recorded conversation, set a question aside: the run gets an answer and returns to working.
- Send a pull request back with a comment: the run gets the comment, returns to working, and can ask again at a new commit.
- Settle wording with a text answer: the pull request isn't sent back for Design.
- Run a ticket through foreman against a scratch docket with a coordinator terminal open: that terminal receives nothing.
- Repeat each after killing `docket connect` partway: nothing is lost or delivered twice.

## Risk or cost
Medium. This changes what foreman is told about approvals. Neither new answer may ever count as approval to merge.

## Visual change
No

## Notes
