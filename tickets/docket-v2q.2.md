---
id: docket-v2q.2
title: "Far tab: text can't be selected or copied, unlike Local"
type: bug
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 302."
---

## For you
On another machine's tab you can select and copy text (ticket bodies, notes, questions, steps, pull request text, IDs) the same way you can on the Local tab. Found by the owner on my_mac on 2026-12-17, looking at the desktop's docket: copying works locally but not on the remote side.

Code read on the working branch (fae1dbf1 and later): Local views route text through the selection module (`selection::` used in prose.rs, drawer.rs, pulls/view.rs, list/view.rs, questions/cards.rs, steps.rs). The far views under `machines/view/` use it in one place only (step_cards.rs); the rest of the far tab renders plain text, and only one explicit copy button (view.rs, `copy_text`) exists. So remote text mostly can't be selected.

## How to check
With a fake far machine (as the docket-21m captures use), drag-select text in the far reader, a far question card, a far pull request and a far list row, then press Cmd-C (Ctrl-C on Linux): the clipboard holds the selected text, as on Local. A window test per surface, next to the existing input_tests/selection.rs tests. Then the owner copies a ticket body from the desktop's docket on my_mac.

## Visual change
Specified
> copying text from things in the remote side doesn't seem to work, it works fine on the local side
