---
id: docket-1ph.16
title: "Answer delivery: a timed-out notice counts as undelivered and the warning blames the coordinator"
type: bug
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #575 as f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc"
stage: "end"
---

## For you
When an answer's notice times out, docket doesn't claim the coordinator missed it. The warning names the terminal it was actually sent to, and a timed-out send reads as "may not have arrived", not as an undelivered answer to resend.

## Why now
Mac docket session mac/t28, 2026-12-23, on a2926043: an owner answer's notice went to the asking terminal (a live owner chat), and `hc send` timed out after the 75 s guard. The window log says `notice_failed` reason "hc timed out", which is `DeliveryError::Uncertain`. The window still counted it in `undelivered_answers` and showed "Answers waiting for <repo>: 1. Choose Resend in Questions." (`crates/docket-window/src/wake.rs:355`), which reads as a coordinator delivery failure. The coordinator route was fine, and the coordinator had already acted on the answer.

## Touches
How the window counts `undelivered_answers` (`crates/docket-window/src/control.rs`, `crates/docket-wire/src/lib.rs`) and the warning text in `wake.rs`: keep uncertain deliveries out of the undelivered count (or count them separately), and name the target terminal in the warning.

## Leaves alone
Real delivery failures and Resend; docket-1ph.10's failed-delivery decision on the Review desk.

## How to check
- A test: a notice whose send times out (`DeliveryError::Uncertain`) is not counted as undelivered, and no "Choose Resend" warning appears for it.
- A refused or failed send still counts and warns, and the warning names the terminal it was sent to.

## Risk or cost
Small; a warning shown less often could hide a real miss, so keep refused sends counted.

## Visual change
Yes

## Notes
- 2026-12-23 user: 2026-12-23 from mac/t28, for the owner (installed a2926043): the owner cannot clear the '!'. The warning says 'Choose Resend in Questions', but the answered question shows only in Review desk -> History -> Answered questions as plain answered, with no Resend control; once the card leaves Questions there is no way to resend or dismiss, and the in-memory failed notice keeps the '!' until the window restarts. The warning never names the question, and the window never shows question IDs. In scope: (a) offer Resend or Dismiss for a timed-out (uncertain) send wherever the answered question is shown, including History; (b) name the question by its title in the warning. The design round pictures both.
