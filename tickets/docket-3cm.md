---
id: docket-3cm
title: "Say when GitHub's limit is reached, and until when"
type: bug
status: deferred
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-30
closed: null
close_reason: null
---

## For you
When GitHub refuses because you are over its rate limit, docket says so and tells you when it will work again, instead of "GitHub unavailable or offline".

## Why now
On 2026-12-30 Approve failed with "GitHub unavailable or offline" while GitHub was up. Nothing on screen said it was a limit, or that trying again straight away would not help.

## Touches
- The message under Approve: "Approval not saved. GitHub's hourly limit is used up. Try again after 11:42 PM."
- The Pull details unavailable button in the header: "GitHub limit reached until 11:42 PM".
- The matching text from docket's commands.

## Leaves alone
- Messages for being offline, signed out or timed out.
- What Approve does when GitHub works.

## How to check
- With a stand-in GitHub that refuses for the rate limit, both places show the limit message with the reset time in local time.
- If the reset time cannot be read, the message says to try again later and gives no time.
- A real outage still says GitHub is unavailable.
- Neither message is cut off at 760 wide.

## Risk or cost
Small.

## Visual change
Yes

## Details
Raised by the owner in chat with a screenshot. The wording is the chat's proposal; the layout stays the same.
