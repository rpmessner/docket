---
id: docket-p9m.24
title: "Send-back receipt says who sent it back and why"
type: feature
status: closed
priority: 3
parent: docket-p9m
blocked_by: ["docket-p9m.23"]
related: []
supersedes: []
discovered_from: docket-p9m.23
labels: ["design"]
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #567 as bf2304a68a14ca22a3dc3abc47baa87c57f82672"
stage: "end"
---

## For you
A pull request card that was sent back says who sent it back and why: you with the reason you typed, or the automatic check with the rule it hit. Today it can only say "Sent back" with the time and the recorded blockers.

## Why now
2026-12-22, from docket-p9m.23's build. The picked "Requirements row" receipt was pictured as "Sent back by Alex" plus a reason, but that was mock data. The shared send-back `Record` keeps only the timestamp, blockers and recipient: no sender, no typed reason and no automatic flag. The local card's Send back is one click, with no reason field. docket-p9m.23 ships the receipt without a sender or reason line.

## Touches
The send-back record (`crates/docket-core/src/pull/sent_back.rs`) gains optional sender, reason and automatic fields in a backward-compatible format. Window Send back gets an optional reason field. The Requirements-row receipt shows them when present, and falls back to today's text for older records.

## Leaves alone
The send-back refusal rules and delivery; Approve and its merge guard.

## How to check
- A new owner send-back with a typed reason shows "Sent back by <owner>: <reason>".
- An automatic send-back shows the rule it hit.
- An old record still reads and shows "Sent back" with the time.
- Old docket binaries still read new records, or the format change is versioned.

## Risk or cost
Medium: a persisted format change, read by other machines' docket. A design round comes first, for the reason field.

## Visual change
Yes

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: owner picked Always-visible field (docket-q-b81210a4b14e7ca1), not the recommendation. The receipts (owner with/without reason, automatic, legacy) are shared by both options and were pictured under Inline composer only: the real build still ships them and captures them as extra states. Record format per the round: a versioned companion <head>.receipt-v1, because old binaries deny unknown fields in sent_back::Record. Keyboard per critique: Send last in tab order, Enter in the field does not submit. Blocked on docket-p9m.23 (its receipt).
- 2026-12-23 user: 2026-12-23 coordinator t5cg: no automatic send-back writer exists at d1d3a1c4 (local button, paired owner action, deferred notice only). This build supports and renders the automatic field from the companion, tested by fixture; nothing writes it yet.
