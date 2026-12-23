---
id: docket-ys4
title: "Park a whole epic from the window, without its ticket number"
type: feature
status: in_progress
priority: 0
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: null
close_reason: null
stage: "review"
---

## For you
From the Board (and wherever else an epic shows), one action on the epic moves it and the work under it to Backlog, with Undo, and one action brings it back. You never need its ticket number or a terminal.

## Why now
Owner, 2026-12-21, asked how to put an epic back into the Backlog. The only working answer was the triage park command with the epic's id. Owner chat then told him to open the epic and use Approval, Move to Backlog; that was wrong. His report: "i'm on the board, I click on an epic it takes me to a akn-ban style board and when i click on any ticket it shows me just htat ticket". He also asked whether it was ticket-by-ticket: he wants the epic as one unit.

## Touches
The epic card on the Board and the epic's own board (the lane view an epic opens into): a Move to Backlog action for the epic, a line saying how many tickets go with it and which stay (separately approved ones), Undo, and a matching bring-back from the Backlog tab. Checks List, Graph and Timeline for the same gap. Any other screen that shows an epic says the same thing.

## Leaves alone
What parking does to tickets on disk (the triage park cascade to children that inherit approval); approving; closing finished epics; ticket-level Move to Backlog.

## How to check
A design round first, at 1198 dark and 658 light, with a realistic epic (some children building, some separately approved): where the action sits on the epic card and on the epic's board, the confirmation with the counts, the Undo, and the epic in the Backlog tab with its bring-back. The owner picks before anything is built. Then: park an epic from the Board without typing an id, see its inherited children in Backlog and its separately approved ones still approved, Undo restores it, and bring-back from the Backlog tab restores it later.

## Risk or cost
Medium. The design has to say what happens to a child whose build is running when its epic is parked, and whether bring-back restores inherited approval for every child or leaves some to approve one by one; owner chat could not confirm either from the code.

## Visual change
Yes

## Details
Read at 87e8c8a9: epic-level controls in `crates/docket-window/src/backlog.rs` (`finished_controls`, `Place::Epic`) offer only Close epic on a finished epic. `reader_approval` in `crates/docket-window/src/go/reader.rs` has Move to Backlog for any ticket in the reader, but the owner found no way to open an epic in the reader from the Board. The README section "To park a ticket" still names Work approvals, which the Review desk replaced.

## Notes
- 2026-12-21 user: [instruction 9c2945fdc77e] From owner chat, 2026-12-21 14:25 EST. The owner on this ticket: "we need that urgently". Asked: start its design round ahead of the other waiting docket work, the same way you put docket-1ph.9 first (you raised its priority to 0). He needs to park an epic now and will not use ticket numbers or a terminal, so if any part can reach him sooner than the full design round (for example the action on the epic card first, the Backlog bring-back after), say so in the round. Constraint: do not file a question on this ticket while it waits for a slot (docket-nwi.36). He has not said which epic he wants to park.
- 2026-12-21 user: [instruction 9c2945fdc77e seen] read the instruction note on docket-ys4
- 2026-12-21 user: [instruction 9c2945fdc77e acting] priority set to 0; design round brief being prepared
- 2026-12-21 user: [instruction 9c2945fdc77e done] priority 0; design round ran first on its grant; pictures at pr-assets 61cb10d2d1d56ac240168c8251d9eec64640f8a3; design question docket-q-d68ba376fed429a3 filed
