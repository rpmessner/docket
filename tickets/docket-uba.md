---
id: docket-uba
title: "One plain kanban flow"
type: epic
status: open
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: null
close_reason: null
---

## For you
Every ticket sits in one column you can see, and that column is the whole truth. New tickets start in Backlog, and there are no Go marks, pauses or holds behind the board.

## Why now
The owner accepted the flow in docs/specs/flow.md (docket-iia, #688, docket-q-0e0e562ab463831b).

## Touches
- The saved ticket state, Home, Triage, Backlog, the start path for builds, and close-out

## Leaves alone
- Slot limits and collision checks, exact-commit merge approval, and project merge rules

## How to check
Looking only at a ticket's column, the owner can say where it is and what moves it next.

## Risk or cost
Large. It replaces Go, pauses, holds as a state, First and inherited epic approval, and reworks screens shipped this week. Each child is its own build, and the old flow stays until the last one.

## Visual change
No

## Details
The five build tickets under this epic come from the last section of docs/specs/flow.md, in order.

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
- 2026-12-29 user: [instruction 6ab648606570] Owner, in chat, 2026-12-29: "let's merge the 'triage' and 'home' pages into one kanban board taht behaves like one and everything else flows downstream from that". The board is now the centre of this epic. (1) docket-uba.2 comes right after docket-uba.1. Start it as soon as the column read in docket-uba.1 is usable, on its branch if need be; do not wait for .3 to .5. (2) One page replaces Home, Triage and the Backlog tab. Every ticket is one card in one column. Moving a card, by dragging or by keyboard, is how its state changes, and it needs no separate approval, pause or First control. List and Graph show the same columns. (3) Layout: take the full-width board from ~/.cache/owner-chat/board-mockups/index.html?v=A (shots/a-small.png and a-mid.png). At 972 x 595 all active columns sit side by side, Backlog and Done fold to strips, the page does not scroll, only a long column does, and the Review desk opens over the board. Do not file a design card. Set Visual change to Specified, quoting the owner: the words above, plus "it never shows columns unless the window is way wider than I usually have it" and "still far too much scrolling" (note on docket-uba.2). Show the result at that size in the pull request. (4) Stop adding to the old pages: finish docket-boo.18 only if it is ready to merge, move whatever docket-boo.11 has into the board, and do not start docket-boo.13. (5) Still open, so keep it as one rule that is easy to change: who may move a card from Backlog to Ready. docs/specs/flow.md lets a coordinator do it; the owner said there should be no Go step and has been asked whether only they may move it. Until they answer, move nothing out of Backlog without their word.
- 2026-12-29 user: [instruction 6ab648606570 acting] coordinator t109m: updating docket-uba.2, telling docket-uba.1, holding docket-boo.11's PR
- 2026-12-29 user: [instruction 6ab648606570 done] uba.2 Specified + started (t10hj) from uba.1 a4ba147e; boo.18 merged #687 (ready); boo.11 merged #690 on owner Approve; boo.13 grant not started; Backlog→Ready owner-only via column::permits_actor
- 2026-12-29 user: [instruction 2428031b5471] Owner, in chat, 2026-12-29: "that whole approval process feels wrong, especially for these projects where I shouldn't even need to approve, they're all personal projects". They are being asked to set docket, skills, dotfiles and foreman to the Prototyping type in docket; only they can do that, and this note does not approve any merge. Prepare for it: Prototyping needs passing checks recorded at the exact head, and current builds write no such record. So for every open and new pull request, after its checks pass, run docket pull record-gate <url> <full head sha> pass <each command run>, and commit builds/<ticket>/gate-results.json with the ticket records, as docket pull record-gate --help describes. Record only checks that really ran and passed at that head. Once docket pull show returns type_prototyping for the pinned head, merge through the normal guard without asking the owner. Until the type changes, Approve still applies. Do not use Personal: it also needs a review entry from the old loop.md, which current builds do not write. Pull requests marked one-way, or touching the shared protectedPaths in factory/factory.yaml, still need Approve. Do not add a script for any of this.
- 2026-12-29 user: [instruction 2428031b5471 acting] Recording passing checks with docket pull record-gate on each open and new PR (#666 first, then uba.4, v33, jaj); Approve still applies until docket pull show returns type_prototyping
- 2026-12-29 user: [instruction d40203ed9e16] Owner, in chat, 2026-12-29, about the rows "Planning you're doing in chat" under Blocked on Home (docket-nwi and docket-p9m): "that shoudln't be a state tickets can even be in". Remove it as a state. On the board a planning ticket sits in an ordinary column like any other ticket, and an epic or planning map only groups tickets: it never gets its own card and is never shown as blocked or waiting for the owner. Something waits on the owner only when there is a real question, step or approval they can open. Cover this with a test in docket-uba.5, which removes the old state code (the planning match in crates/docket-core/src/ticket_state.rs and Target::Planning in ticket_state/blocked.rs), and check that the board from docket-uba.2 already behaves this way. Do not patch the old Home page. Closing docket-nwi, docket-p9m and their leftover tickets is being asked separately; do not close them on this note.
- 2026-12-29 user: [instruction d40203ed9e16 seen] Goes into the docket-uba.5 brief when its slot comes: remove the planning match in ticket_state.rs and Target::Planning in blocked.rs, add a test, check the docket-uba.2 board gives epics and planning maps no card or blocked state; old Home not patched; no closes on this note
- 2026-12-29 user: [instruction ec73e76e33ee] Owner, in chat, 2026-12-29: "why are we still only runnign so few builds at a time? we're SO SLOW" and "this shit should've been finsihed weeks ago". docket-uba.5 is unblocked and has a slot: start it now, ahead of everything else, because it is what puts the board in front of the owner. Run docket-4u1 and docket-zly alongside it (the block on docket-zly is gone). docket-boo.13 tests the old Home page and will not be built, yet it keeps being granted a slot: move it to Backlog. From now on, when one ticket waits on another, start it from the unmerged branch as soon as that work is usable, as you did for docket-uba.2, instead of waiting for the merge.
- 2026-12-29 user: [instruction ec73e76e33ee acting] Starting docket-uba.5 now, docket-4u1 started (t10hy), docket-zly starting; moving docket-boo.13 to Backlog
- 2026-12-29 user: [instruction d40203ed9e16 acting] Built in docket-uba.5 (#705)
- 2026-12-29 user: [instruction d40203ed9e16 done] Planning state removed with a test in #705 (docket-uba.5), merged f0a9e26d
- 2026-12-29 user: [instruction 571858350d33] From owner-chat. The owner rejects having the board switched off beside the old flow. Their words: 'SWITCHED OFF? WTF would it even have an option to be switched on or off w/ other code running at hte same time? in what world is that a sane result?' This replaces the old-pages-until-the-switch answer in docket-q-bd920aa247767c90 and the owner-run switch from docket-uba.5. Start docket-uba.7 now, ahead of everything else: every project moves over on install, with no owner command, and the old pages and flow are deleted. Do not ask the owner to run docket column switch. If it is faster, land the automatic move and the window change first and the remaining deletion right behind it, both inside docket-uba.7. Uncertain cards go to Backlog without a card to the owner. Nothing may start by itself after the move. Send the skills, dotfiles, foreman and form-engine coordinators anything they must change.
- 2026-12-29 user: [instruction 571858350d33 acting] Starting docket-uba.7 build
- 2026-12-30 user: [instruction 01bed60aa818] Owner, in owner chat 2026-12-30: "do you need to plan more or can you go implement?" Start docket-uba.10 and docket-uba.11 now, side by side with the board build docket-uba.7; do not wait for it. They are docket half of foreman replacing the coordinators; the foreman half runs at the same time on fm-2hj. Agree the new field names with the foreman coordinator t109g first, then keep the recorded conversations as the shared contract. docket-uba.11 decides what merges without the owner, so give it a separate review. docket-uba.9 (graph) still waits. docket-uba.8 is a bookmark for the design page and keeps being granted a slot: do not start it. File no owner card for anything the two tickets settle.
- 2026-12-30 user: [instruction 01bed60aa818 acting] uba.10 and uba.11 slots redeemed, worktrees from origin/main 56536123; field names being agreed with t109g
