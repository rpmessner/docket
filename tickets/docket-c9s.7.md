---
id: docket-c9s.7
title: "Tickets record who raised them, from what and when"
type: feature
status: closed
priority: 2
parent: docket-c9s
blocked_by: ["docket-c9s.3"]
related: []
supersedes: []
discovered_from: docket-c9s.3
labels: ["design"]
created: 2026-12-22
closed: 2026-12-24
close_reason: "merged #576 as 2191c49974a0d1277c522e46c9466e48ee88a238"
stage: "end"
---

## For you
Each ticket records who raised it, from what (an owner chat, an Inbox message, a build's report, another ticket) and when, so Work approvals can show its origin truthfully.

## Why now
2026-12-22, from docket-c9s.3's build: the owner asked for origin (who raised it, from what, when) on each Work approvals row. Only the filing date and an optional discovered_from ticket exist, so the row shows 'Filed <date>' and the source ticket, never who raised it.

## Touches
An optional provenance field on tickets, written by docket new from its caller (owner chat, Inbox, coordinator, build report), and the Work approvals Origin line.

## Leaves alone
discovered_from; existing tickets (no backfill guesses).

## How to check
- A ticket filed from an owner chat records the owner and the chat as its source.
- Its Work approvals row shows them.
- An old ticket shows today's 'Filed <date>'.

## Risk or cost
Medium: a ticket format addition read by other machines; callers in the skills repo must pass it.

## Visual change
Yes

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: owner picked Labelled (docket-q-46f8a3b94817178d), not the recommended Compact: 'Raised by' (name · date) and 'Source' on two aligned lines; old tickets keep 'Filed <date>'. Record per the round: optional front-matter provenance {raised_by, source_kind owner_chat|inbox_message|build_report|ticket, source_ref, raised_at}, set by docket new --provenance; refuse malformed; no private chat text, message bodies or machine paths; no backfill. Rollout: the codec rejects unknown keys, so readers ship before any writer uses it. Blocked on docket-c9s.3 (the row it extends). Skills callers passing provenance are a skills follow-up after merge.
