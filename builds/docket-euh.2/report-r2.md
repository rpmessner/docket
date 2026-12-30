# Links and folds build

Option A replaces boxed navigation with directional links. The Backlog heading folds its own group; Bring back epic remains a separate action. Board’s finished list has its own up/down disclosure. No destination, approval action, tab, filter, or history behavior changed.

## Try it

Open Backlog. Click an epic’s name, count, or summary to fold that group. With its heading focused, press Enter to reopen and Space to fold again. In Review desk, open the queue menu, History, and Results. The menu trigger still points down; its destinations point right. The Results return points left, and Open on GitHub points out.

## Pictures and checks

Captured: eef5ea3dc9affd0b768b6accd80a50fbaab1678b 8c486aa4bd1423d43bbe015cff9e77b9dd19c814

[Evidence manifest](evidence/manifest.json): all six changes at 1600 × 900, light theme, in private headless Sway with the same harbour tickets and fake forge on both sides. Companion pairs show [History](evidence/history-after.png), [the folded heading](evidence/backlog-folded-after.png), and [Show fewer](evidence/show-fewer-after.png). [Greyscale crops](evidence/greyscale.png) show the arrows without relying on color.

- Main: clicking the title did not fold. Head: clicking the title folds, [Enter reopens](evidence/backlog-keyboard-open.png), and [Space folds again](evidence/backlog-keyboard-close.png). The native session and windows were closed.
- The Backlog GPUI regression failed on main at the count click. On head all six Backlog tests passed, plus the accessibility-tree test and the Results keyboard-return test.
- The shared-control guard rejected a planted raw link in the real window source tree. Its fixture also plants a button, dropdown, tab, link and cursor-only control. The guard permits the existing per-file control markers; it checks source conventions, not rendered pixels.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0; all 1,270 window tests passed. `docket check` returned valid with unrelated ticket warnings. The native fixture pictured Open on GitHub without opening a real browser.

## Control inventory

| Screen | Changed | Kept, and why |
| --- | --- | --- |
| Review desk and History | History, Open History, Open decisions, Open decision on a delivery, Results, and narrow Back/Resume links. The queue menu’s All decisions, Questions, Pull requests, Your steps, Go approvals, and To read entries use forward arrows. | Queue and order triggers still open menus. History filters and the item/queue tabs select a view. Decision rows open records as a whole; those rows are not link buttons. |
| Results | Return to the current queue. | Document tabs, source references, comments and Accept/Send back keep their existing treatments. Only the return link was in this pick. |
| Pull requests | Open on GitHub and Review in Questions. | PR title rows open the reader; View run and check/image references are content links. Filters, Approve, Send back and Close keep their roles. |
| Backlog | All group headings, including No epic. | Ticket rows open the reader as a whole. Bring back epic, ticket decisions, undo, and Focus change state or act outside the window. |
| Board | Finished: Show all / Show fewer through the shared kit. | Epic/ticket cards and their open controls belong to the Board layout; no Board restyle. |
| List, Graph, Timeline | None. | Ticket/epic rows, canvas nodes, Epic map, graph Back and blocker links, graph Show less / +N, and timeline cards stay in their specialized layouts. Tabs, find, filters, jump menu, and zoom are not boxed destination links. |
| Settings and Model defaults | Back, History, Back to settings, and All steps use the shared link. | Project rows, settings sections, history entries, and setup steps keep their existing row/tab treatment. Settings inputs and save/discard remain form controls. |
| Question and step readers | Back to question, Back to questions, and Back to steps. | Evidence links, design images, step documents, step details, diagram source, and viewer navigation keep their content-specific controls. |
| Work approvals, messages, withdrawn items | None. | Owner/evidence links, Open item, Back to list in the older readers, withdraw/disclosure headings, and the full-message fold keep their existing reader treatment. Approval, Mark unread, Save, Dismiss and retry write or refresh. |
| App chrome, remote projects, pairing, builds | None. | Machine/project/page tabs, navigation shortcuts, project picker, check-ins, connect/resume and version menus retain their existing semantics. Focus remains an action. |
| Home and Triage | Not present in the pinned base. | No code from the parallel builds was taken. |
