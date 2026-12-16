---
id: docket-y88
title: "An inbox for what agents tell you"
type: feature
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-16
close_reason: "Merged as pull request 254 at 3467222; combined gate exited 0 at three test threads; docket message new, ls, show and the Decisions Inbox tab installed."
---

## For you

A place in the window where the things an agent tells you collect: answers to something you asked, a finding, a "this is ready to try". Each one stays until you dismiss it or save it, so nothing an agent said is lost between other messages.

## Why now

On 2026-12-15 you wrote: "maybe we should also have a section for answers that you give; lots of times you will answer inline, but so much is happening i cannot see it in between the other things; maybe we can have like an inbox or something that lets you read answers from agents and dismiss them or save them, probably should do a full design pass first".

## Touches

To be decided in the design pass: how an agent files a message for you (a new record beside questions and steps, written with a docket command), where the inbox lives in Decisions, what dismiss and save mean, how it relates to Questions, Your steps, Answered and the "Waiting on you" group in Work approvals (you asked the same day why there are two places for what waits on you).

## Leaves alone

Questions and steps as records. Herdr keeps what is live; this is the record of what was said.

## How to check

First a design pass: a short spec of the record and its states, and pictures of the inbox at 658 and 1198 with a realistic day of messages (thirty, long and short, from four agents, some answering your own questions), for you to pick from. Nothing is built before your pick.

## Risk or cost

A second stream of things to read: if everything an agent says lands here it becomes noise. The design pass must say what qualifies.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
- 2026-12-15 user: 2026-12-15 owner: "i'm wondering if we should separate out the roles of the 'coordinator' with the session the owner communicates with?" The inbox is the channel that would make that split work: a coordinator that reports through records (questions, steps, pull requests, messages) and a separate session the owner talks to, which reads those records. Design the message record with that in mind (a coordinator with no chat must be able to say everything it needs through it).
