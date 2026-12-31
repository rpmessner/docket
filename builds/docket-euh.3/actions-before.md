# Window actions before the approval-menu prototype

Baseline: main `6d5667c9` (#647). Source inventory of the window’s user-facing action routes, including conditional controls; not a claim that every route has been exercised. The Backlog and Work approvals rows below are the action-preservation checklist for this ticket.

## Backlog and Work approvals: preserve each route

| Where / state | Action and current way in | Source |
| --- | --- | --- |
| Backlog, any group | Show/Hide tickets via the heading’s labelled button. Open an individual ticket by its title. | `backlog/groups.rs`, `backlog.rs` |
| Backlog, parked epic | Bring back epic from the heading’s filled key; feedback offers Undo. The fold is separate. A heading for an epic not itself parked has no group restore action. | `epic_park.rs`, `backlog/groups.rs` |
| Backlog, new ticket or epic | Approve (or Approve epic + N) by the filled key if eligible; Keep in Backlog by the second key. The new row does not offer Close as stale. | `go/new.rs` |
| Backlog, kept or parked-with-epic ticket | Approve by the filled key. If an ancestor is approved, Use epic approval is filled and Approve is a separate key. Close as stale opens Cancel / Confirm close. Undo and error feedback are separate from the row. | `backlog.rs` |
| Backlog, incomplete kept ticket | The locked approval key requests the missing proposal on activation; the notice explains the missing material and shows request feedback. This is a useful action, not a no-op disabled approval. | `backlog/notice.rs` |
| Both lists, ticket number | Copy ticket number is already a context action where the number is selectable/registered; the controls spec adds a direct way from Backlog’s ⋯. Keep selection, links and context-menu access. | `number.rs`, `selection`, `menu/popup.rs` |
| Work approvals, new ticket / epic | Open title / expand proposal, then read facts and linked tickets. Approve or Approve epic + N; Keep in Backlog beside it. Far-machine Keep is shown disabled with a list-level explanation. | `go/new.rs`, `go/view.rs` |
| Work approvals, awaiting | Approve eligible work / epic; Move to Backlog opens its reason form on local rows (submit or cancel). A routed row calls the remote action. A bulk bar offers Approve all ready, then its existing review/confirmation; leave it alone. | `go/view/awaiting.rs`, `backlog.rs`, `machines/work.rs` |
| Work approvals, finished epic | Close epic, then Confirm or Cancel. Undo reopens without restoring approval. | `go/view.rs`, `backlog.rs` |
| Work approvals, approved ledger | Expand/collapse sections or work details; open ticket, dependency, question, step, pull, or evidence where present; focus terminal when live. Where supplied, Remove Go and Move to Backlog are separate keys. Inherited approval omits a direct withdrawal on a far row; local choices and build-state locks apply. Receipt, Undo and Retry remain outside the row menu. | `go/view/ledger.rs`, `go/approved.rs`, `go/view.rs`, `go/receipts.rs` |
| Work approvals, other scopes | All projects: open project queue. Other machine: open remote row and use supported routed actions; respect unavailable states/reasons. Approval in a full review card or ticket reader is a separate surface. | `go/view.rs`, `go/reader.rs`, `machines/work.rs` |

Normal routes are pointer activation and, for focusable controls, Tab then Enter/Space. Disclosures and forms also have their own keyboard handlers. Existing keyboard gaps (plain title click targets, for example) are not evidence of an alternative keyboard route; test the proposed row action routes directly.

## Rest of the window: do not change in this round

| Surface | Existing entry points and actions |
| --- | --- |
| Window / top bar / project picker | Choose machine / project / All projects; open project and machine menus; switch, pin/unpin or show tabs; open settings or shortcuts; open Builds; change build limit; retry connection/loading; navigate between Tickets and Decisions or close a reader/pane. |
| Tickets: Board / List / Graph / Timeline | Open ticket/epic, navigate breadcrumb/back or jump to another epic, fold/expand groups and show more, switch sort/filter/status/view options, follow blockers and related links, select and copy IDs; focus/open build or chat, inspect evidence/documents, approve in bulk where offered. Timeline triage offers Still wanted, Move to Backlog, Close as stale, confirm/cancel and Undo. An epic can be parked or closed where offered, with confirmation. |
| Ticket reader / document / evidence | Back/close; open parent, children, related tickets, branch/PR/decision, source documents or external links; open/copy ID, select/copy prose, open screenshot, expand Mermaid, open agent chat or try again; Approval menu: Approve, Approve separately, Remove Go, Move to Backlog, and form/Undo/Retry when applicable. |
| Review Desk / Needs you / History | Switch queues and Open/Done or History; open queue, question, step, inbox item, pull, Work approvals, result, associated ticket/PR; back, add/edit/select text, zoom/view evidence, cycle design options and attachments, jump to linked content. Question routes: select choice, accept recommendation, type/send answer, ask for more evidence, Not now where offered, retry/reopen/Send again when applicable. |
| Steps / results / inbox | Step card: copy/run action, open links and ticket, Done, Done with a result, Cannot do and submit/cancel; retry, reopen or focus chat where offered. Result: open result or picture, add/save/cancel comments, Accept, Accept and next, Send back (with comments when present). Inbox: open, follow source and mark read where offered. |
| Pull requests / pictures | Open pull or ticket, open on GitHub, view files/checks/evidence, refresh/try again, Approve or Send back and confirm; open design pictures, choose before/after, move between pictures, change zoom/fit and close. Context routes duplicate open/copy/send-back actions where applicable. |
| Settings / machine setup / update | Pick settings section, edit options/rules/paths, Save or Discard, open change/history details and restore where offered. Add/pair machine, copy pairing command, confirm/cancel, retry, switch machines; focus coordinator or resume session. Update prompt: update/restart, retry or dismiss when applicable. |
| Shared context menus / editing | Right-click the target or use its keyboard menu entry; open ticket/question/pull/evidence/browser, preview, view pictures, send back or send again, copy ID/link/command/selection, cut/paste/select all, switch/show/pin/unpin project; arrows move, Enter invokes, Escape exits. Viewer, search/filter, text editor and pane shortcuts remain as listed in the window’s Shortcuts view. |

Sources for the cross-window sweep: `view/`, `board/`, `list/`, `graph/`, `timeline/`, `drawer/`, `questions/`, `steps/`, `results/`, `answered/`, `pulls/`, `viewer/`, `menu/`, `machines/`, `connection/`, `pairing/`, `update/`, `evidence.rs`, `issue_chat.rs` and `open_build.rs` under `crates/docket-window/src/`.
