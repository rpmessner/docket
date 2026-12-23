---
id: docket-p9m.23
title: "Send back fails with 'Send-back changed' every time on a stale card, and nothing says why Approve is disabled"
type: bug
status: closed
priority: 1
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #547 as b8a4989cc4726b5425828a5c1d11aab65ba36483"
stage: "end"
---

## For you
Send back on a pull request card works when the card is out of date: the window refreshes the card by itself and keeps what you typed, instead of failing with "Request not saved. Send-back changed. Refresh pull requests." every time you press it.

## How to check
Window input tests with a send-back record on disk that differs from the one the card last loaded (another writer saved one, or an earlier send-back at this head was already delivered): pressing Send back refreshes the card, keeps the typed text in the field, and then either sends (when sending is still allowed) or says in plain words why it can't (for example "Already sent back at this head", with when). Pressing it twice never repeats the same error with nothing changed. A card whose Approve is disabled says why next to the button. The CLI path refuses a stale record exactly as today.

## Visual change
Yes

## Details
Reported 2026-12-21 13:14 from an owner chat on the Mac, at the owner's request, with docket 87e8c8a9 there. On one card of the Pull requests tab: Send back failed with "Request not saved. Send-back changed. Refresh pull requests."; pressing it again failed the same way; "Approve on Local" was greyed out on the same card; the footer read "10 running: all slots busy - 2 lent". He could not act on the card at all. A screenshot is on that machine's Desktop (not copied here).

Where the message comes from: `Attempt::publish` in `crates/docket-core/src/pull/sent_back.rs` refuses when the record on disk for this pull request and head is not the `previous` the caller loaded, or when that previous record was already delivered (`Delivery::Sent`). Both make a second press fail identically unless the window reloads its copy first, and the second case can never succeed at the same head: the card should say the request was already sent instead of offering Send back.

Not determined: which of the two it was on that card, and why Approve was disabled (it may be the same already-sent-back state, which blocks approval at that head). The build reproduces both with fixtures and says which. If the typed text was lost on failure, keep it.

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg, from the Mac owner chat: the card already had a delivered send-back at that head, made automatically (a design gap: the Before picture was 9509 px tall, over the 8192 limit) eight minutes before the owner pressed Send back; the card did not show that a send-back was already there. Then the head changed. So it is the already-delivered case: the card must show an existing send-back (who, why, when) and not offer Send back again at that head.
