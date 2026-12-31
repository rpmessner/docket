# Review desk: two ways to place the actions

**A · One cluster.** Chat, ⋯ and the filled button sit together at the right edge. The menu opens above ⋯. This keeps related actions together, but the icons move left when the button label grows.

**B · Tools left, decision right.** Chat and ⋯ stay at the left edge of the footer. The filled button stays at the right. The menu opens above ⋯, and a failed chat shows its retry line below the tools.

**Pick B.** Chat and ⋯ stay put when Accept becomes Send answer or Send back with your comments. A is easier to scan at a glance because the controls sit together. In B, the shared footer still groups them, and the longer gap separates tools from the decision that records a response.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-euh.4/question-action` — Accept gives way to Send answer once you type. The recommendation is still available in ⋯, alongside Ask for more evidence and Not now. | [Empty](design/before-question.png) · [Typed](design/before-question-typed.png) | [Empty](design/A-question.png) · [Typed, menu open](design/A-question-menu.png) | [Empty](design/B-question.png) · [Typed, menu open](design/B-question-menu.png) |
| `docket-euh.4/pull-action` — Approve stays filled on a clear pull request. With blockers, Send back is filled and ⋯ shows why Approve is unavailable. | [Clear](design/before-pull.png) · [Blocked](design/before-pull-blocked.png) | [Clear](design/A-pull.png) · [Send back menu](design/A-pull-menu.png) · [Blocked](design/A-pull-blocked.png) · [Why Approve is unavailable](design/A-pull-blocked-menu.png) | [Clear](design/B-pull.png) · [Send back menu](design/B-pull-menu.png) · [Blocked](design/B-pull-blocked.png) · [Why Approve is unavailable](design/B-pull-blocked-menu.png) |
| `docket-euh.4/step-action` — Done stays filled. Done with a result and Cannot do move behind ⋯. | [Step](design/before-step.png) | [Step](design/A-step.png) · [Menu](design/A-step-menu.png) | [Step](design/B-step.png) · [Menu](design/B-step-menu.png) |
| `docket-euh.4/results-action` — Accept is filled until you leave a comment. Then Send back with your comments takes its place, and the accept actions move behind ⋯. | [No comments](design/before-results.png) · [With a comment](design/before-results-commented.png) · [Menu](design/before-results-menu.png) | [No comments](design/A-results.png) · [With a comment](design/A-results-commented.png) · [Menu](design/A-results-menu.png) | [No comments](design/B-results.png) · [With a comment](design/B-results-commented.png) · [Menu](design/B-results-menu.png) |
| `docket-euh.4/chat-status` — The chat icon sits next to ⋯. If chat fails to open, a message explains what happened and offers Try again. | [Before failure](design/before-question.png) · [Failed](design/before-chat-failed.png) | [Before failure](design/A-question.png) · [Failed](design/A-chat-failed.png) | [Before failure](design/B-question.png) · [Failed](design/B-chat-failed.png) |

The pictures are native 1600 × 1000 light-theme captures from normal builds in private Sway, using a made-up harbour project. Current main is `22a8f946` (merge of #662). The prototypes reuse the shared key, icon and row-menu controls.

## Ticket checks

| Check | A | B |
| --- | --- | --- |
| Each card matches its row | The pictured reader states follow the table. Clear-PR Send back opens the reason form as a preview only; main refuses to save it unless there is a blocker. | Same. |
| Clearing what you typed brings Accept back | Cleared the question in Sway and compared the footer to its empty-state capture. | Same. |
| Blocked pull request: Send back filled, Approve dimmed with reason | Both visible in the blocked menu picture. The reason is text, not just a disabled color. | Same. |
| Results with comments: Send back with your comments filled | Shown after saving a comment; was Accept before. | Same. |
| Chat failure gives a message and retry | Shown after opening the synthetic chat. The retry sits below the action cluster. | Shown after opening the synthetic chat. The retry sits below the tools. |
| Every existing action still reachable, by mouse and keyboard | The menu keeps the pictured secondary actions, including the three existing Accept and next destinations. Used the keyboard to reach the clear-PR reason preview. This round does not verify every keyboard route, form submission, receipt, or another machine's reader. | Same. |
| One filled button per pane | One in the pictured review pane. The chat-error line has a separate outlined Try again. If the one-labelled-button rule also counts the error line, both options need an explicit exception or a different retry treatment. | Same. |

In both options the filled key is the first thing you see in the footer. B gives up A's tight grouping for a menu that stays in the same place. The menus open above the footer without moving the card. Both use the kit's normal label sizes; the longer Results action fits at this width. The light-theme key has 6.0:1 text contrast, but the kit dims the disabled Approve label to about 2:1. Use readable muted text for its label in the build; keep the disabled behavior and reason.

The real build still needs to keep the choice and design answer controls intact, verify alternate readers and paired machines, and exercise the confirmation and recovery paths against the original action inventory. The clear-PR preview changes no saved decisions; the build must reconcile that spec row with main's current blocker-only rule.
