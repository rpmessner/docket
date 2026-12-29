---
id: docket-jh1
title: "Send back says \"no coordinator to tell\" while the repo coordinator is live"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #534 as c52f0ae3f84f93a037af97be6a790ed6200ca16f"
stage: "end"
---

## For you
When you send a pull request back from the window, the repo's live coordinator gets the notice, instead of the card saying "no coordinator to tell".

## Why now
On 2026-12-21 at 19:13Z the owner sent skills PR 298 back for conflicts. The card said "Sent back · no coordinator to tell", and the sent-back record (`~/.local/share/docket/sent-back/rpmessner/skills/298/67ef0a0….json`) has delivery `local`. Skills' coordinator was live at the time as t5c8 (role=coordinator, cwd ~/dev/utils/skills).

Also live: work_mac/t2d, role=coordinator, where "skills / coordinator", cwd /Users/ryanmessner/dev/skills. That second coordinator, or the missing `watch` list in ~/.config/docket/config.toml, may be why no contact was found. Not confirmed.

## Touches
How the window picks the contact for a send-back (`deliver_approval_notice` in pulls.rs, and route resolution in docket-core coordinator.rs).

## Leaves alone
Approve and its merge guard.

## How to check
With one live local skills coordinator, a send-back from the window reaches it, and the card reads "sent to <name>". With two candidates on different machines, the card names the conflict instead of "no coordinator".

## Risk or cost
Small.

## Visual change
No

## Details
Reported from skills owner-chat t5c9.

## Notes
- 2026-12-21 docket: Backlog: Created without an approved epic
- 2026-12-21 user: 2026-12-21 coordinator t5cg: the fix adds a visible card line ('Sent back · coordinator conflict' naming the candidates) although Visual change is No; captures requested from the build so the owner sees the wording before merge.
