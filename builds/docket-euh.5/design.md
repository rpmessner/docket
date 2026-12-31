# Ticket approval: two options

**A · Actions together.** The approval status stays on the left. **Approve** sits beside **⋯** on the right, so you look in one place for all ticket actions. If approval is unavailable, the reason appears under the status.

**B · Approve beside the status.** You read **Not decided** and see **Approve** next to it. When you can't approve, the reason sits directly below that pair. **⋯** stays on the right with Chat.

**Pick B.** When the ticket can't be approved, the reason is directly below the disabled button instead of across the footer. When you can approve, the filled button stands apart from Chat. A is better if you expect every action in the bottom-right corner.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-euh.5/direct-approve` — Approve in one click from an undecided ticket or a ticket in Backlog. A Backlog ticket has no ⋯ if there are no other actions. | [Undecided](design/before-undecided.png) · [Backlog](design/before-backlog.png) | [Undecided](design/A-undecided.png) · [Backlog](design/A-backlog.png) | [Undecided](design/B-undecided.png) · [Backlog](design/B-backlog.png) |
| `docket-euh.5/ticket-actions` — ⋯ holds Pause and Move to Backlog where they apply. A ticket approved on its own has Remove approval. A ticket approved through its epic has Approve separately instead. Closed tickets have no approval controls. | [Undecided](design/before-undecided-menu.png) · [Approved](design/before-approved.png) · [Approval menu](design/before-approved-menu.png) · [Epic approval](design/before-inherited-menu.png) · [Closed](design/before-closed.png) | [Undecided](design/A-undecided-menu.png) · [Approved](design/A-approved.png) · [⋯ menu](design/A-approved-menu.png) · [Epic approval](design/A-inherited-menu.png) · [Closed](design/A-closed.png) | [Undecided](design/B-undecided-menu.png) · [Approved](design/B-approved.png) · [⋯ menu](design/B-approved-menu.png) · [Epic approval](design/B-inherited-menu.png) · [Closed](design/B-closed.png) |
| `docket-euh.5/approval-refusal` — A disabled Approve button has a reason you can read without opening a menu. | [Missing answer](design/before-incomplete.png) | [Reason under the status](design/A-incomplete.png) | [Reason under the button and status](design/B-incomplete.png) |

All pictures are native 1600 × 1000 light-theme captures with made-up harbour tickets. Current main is `22a8f946` (#662). Each picture comes from a normal dev build in private Sway with stub Herdr and forge endpoints. Neither option changes the ticket header or the existing Chat control.

## Ticket checks

| Check | A | B |
| --- | --- | --- |
| The right button and menu for undecided, approved, epic-approved, Backlog, and closed tickets. | All five pictured. Approve is on the right when it applies. | All five pictured. Approve is beside the status when it applies. |
| Say why a ticket can't be approved. | Pictured with the missing **How to check** answer. You read the reason on the left and the disabled button on the right. | Same reason, directly below the status and disabled button. |
| Do first is the button once Triage adds it. Pause stays in ⋯. | Main has Pause but not Do first. ⋯ is the only approval control on an approved ticket today. If Do first lands first, put its unfilled button beside ⋯. Not pictured. | Same scope. If Do first lands first, put its unfilled button beside the approval status. Not pictured. |
| Keep every action reachable by mouse and keyboard. | The pictures account for Approve, Approve separately, Remove approval, Move to Backlog, and Pause. Chat stays where it was, outside the approval menu. | Same actions. Only the position of the primary button and the reason changes. |

For both options, I clicked **Approve** once and checked the saved mark. I reopened the ticket, used **Escape** to dismiss ⋯, and reopened ⋯ with **Down**. I reached the existing **Pause until** form and the **Move to Backlog** prompt from the menu. Keyboard **Remove approval** cleared the mark and moved the ticket to Backlog, as on main.

Before shipping, verify Tab order, direct keyboard approval, Approve separately, Backlog approval, and the remaining refusal states on the real build. The scratch forge and Herdr stubs do not verify remote tickets or Chat. If Do first lands, verify its button and the Pause menu entry together. Both prototypes leave the existing worded Chat button in place, so an undecided footer with Chat still has two worded controls if the one-button rule is applied to the whole footer.
