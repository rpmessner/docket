# Backlog and Work approvals: choose the ⋯ menu

**A — Floating menu.** ⋯ opens a small, icon-led menu next to the row. It opens upward near the bottom of the window. The list stays put.

**B — In-row menu.** ⋯ opens a labelled action tray inside the row. The tray never covers another ticket, but it pushes the rows below it down until you close it.

**Pick A.** Both remove the wall of filled buttons and keep approval one click away. A lets you sort a list without losing your place. In B, opening a menu near the bottom can mean scrolling again to reach its last action. Start with [A open](design/a-backlog-menu.png) and [B open](design/b-backlog-menu.png).

## Before and after

Both options show an unfilled Approve or Use epic approval key where approval applies. Approved rows and finished epics can have just ⋯. Closing actions come last, in red, and keep the existing confirmation. Refused actions are dimmed with a reason; actions that do not apply are left out. The parked epic heading keeps its unfilled Bring back epic key and has no empty menu. Hide tickets is unchanged here: the heading fold belongs to docket-euh.2.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-euh.3/row-keys` — unfilled Approve and Use epic approval; unfilled Bring back epic on the heading; Approve all ready unchanged | [Before](design/before-lists.png) | [After](design/a-lists.png) | [After](design/b-lists.png) |
| `docket-euh.3/backlog-kept` — Approve on its own, Copy number and Close as stale move into ⋯ when applicable | [Before](design/before-lists.png) | [Open](design/a-backlog-menu.png) | [Open](design/b-backlog-menu.png) |
| `docket-euh.3/backlog-new` — Keep in Backlog and Copy number go into ⋯; no Close as stale on a new ticket | [Before, lower left](design/before-lower.png) | [Open](design/a-backlog-new.png) | [Open](design/b-backlog-new.png) |
| `docket-euh.3/proposal-refusal` — show why approval is refused; make the existing proposal request explicit as Ask for a proposal | [Before, third left row](design/before-lists.png) | [Open](design/a-refused-menu.png) | [Open](design/b-refused-menu.png) |
| `docket-euh.3/work-new` — Keep in Backlog moves from the Work approvals row into ⋯ | [Before, top right](design/before-lists.png) | [Open](design/a-keep-menu.png) | [Open](design/b-keep-menu.png) |
| `docket-euh.3/work-awaiting` — Move to Backlog moves into ⋯; its reason form stays | [Before, right](design/before-lower.png) | [Closed](design/a-lower.png) · [Open](design/a-move-menu.png) | [Closed](design/b-lower.png) · [Open](design/b-move-menu.png) |
| `docket-euh.3/work-approved` — Move to Backlog and Remove Go go into ⋯; here both are refused because build state is unknown | [Before, bottom right](design/before-lower.png) | [Open](design/a-work-refused.png) | [Open](design/b-work-refused.png) |
| `docket-euh.3/close-confirm` — Close epic moves behind ⋯; Close as stale still asks before closing | [Before](design/before-close-confirm.png) | [Confirmation on left; epic menu on right](design/a-close-confirm.png) | [Confirmation on left; epic menu on right](design/b-close-confirm.png) |

## What was checked

- [Action inventory](actions-before.md), taken from main `6d5667c9` before the prototype. Pictures use that build and both native GPUI prototypes at 1600 × 1000 in private headless Sway, with a light theme and a made-up Harbor project.
- In A, one click saved approval on a Backlog row (`harbor-5`) and a Work approvals row (`harbor-6`). The mouse kept `harbor-3` in Backlog from Work approvals. Tab reached the ⋯ on Backlog row `harbor-4`; Down opened it, Escape closed it, and Down then Enter reopened it and saved Keep in Backlog. Move to Backlog opened the reason form. Close as stale and Close epic showed the current confirmation without closing either ticket.
- This is a design round, not release code. Remote actions, complete keyboard and accessibility coverage, and other widths/themes are still for implementation. The prototype commit is `a33f6405` on `feat/docket-euh.3-approval-menu`. To rerender, build `docket-cli` there and set `DOCKET_APPROVAL_PROTOTYPE=A` or `B` when launching the binary against a private fixture. Do not try the prototype on real tickets.
