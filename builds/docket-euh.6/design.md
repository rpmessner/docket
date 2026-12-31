# Controls on another machine: two options

**A · Actions on the right.** Backlog puts Bring back and ⋯ inside the card, on the same line as its number. Questions, steps, and pull requests put their button and ⋯ together at the lower right. Back to list stays at the upper right of the reader, now as a link.

**B · Actions under the text.** Backlog and the Review desk put the button and ⋯ under the words they act on, aligned with the left edge of the text. The reader starts with a Back to list link above the ticket number.

**Pick A.** Backlog shows the same three tickets in 87 fewer vertical pixels than B, and the actions line up when you scan down the list. B is easier to read straight down, but its open step menu covers the instruction. In A, keep the menu inside the pane's right padding rather than letting it touch the window edge.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-euh.6/backlog-actions` — Bring back moves inside its card and stays unfilled. The epic says Bring back epic. ⋯ offers Copy number, which works on this machine. | [Backlog](design/before-backlog.png) | [Backlog](design/A-backlog.png) | [Backlog](design/B-backlog.png) |
| `docket-euh.6/question-actions` — Each question keeps Accept or Send answer next to ⋯. Accept is unfilled when it repeats. | [Questions](design/before-questions.png) | [Questions](design/A-questions.png) | [Questions](design/B-questions.png) |
| `docket-euh.6/step-actions` — Done is unfilled when it repeats. Done with a result and Cannot do stay in ⋯. The draft uses an × tool labelled Cancel. | [Your steps](design/before-steps.png) | [Your steps](design/A-steps.png) | [Your steps](design/B-steps.png) |
| `docket-euh.6/pull-actions` — When pairing is required, Pair windows is the only worded button and ⋯ explains why Approve is unavailable. Send back stays filled on the one pull with blockers. Open on GitHub stays a link. | [Pull requests](design/before-pulls.png) | [Pull requests](design/A-pulls.png) | [Pull requests](design/B-pulls.png) |
| `docket-euh.6/reader-links` — The remote reader's back and document routes use directional links instead of keys. The approval footer stays put. | [Ticket reader](design/before-reader.png) | [Ticket reader](design/A-reader.png) | [Ticket reader](design/B-reader.png) |
| `docket-euh.6/offline-actions` — Cached cards keep their layout and dim Bring back and Done. The connection notice explains what happened. Copy number and local step drafts remain available. | [Disconnected](design/before-offline.png) | [Disconnected](design/A-offline.png) | [Disconnected](design/B-offline.png) |

The comparison uses native 1600 × 1000 light-theme captures. The baseline is `origin/main` at `f86818db`, before the docs-only #669. A and B are normal dev builds from prototype commit `5c2a0068`. All three ran in private headless Sway against the fictional Boathouse machine and Harbor project, with stub Herdr and forge endpoints.

## Ticket checks

| Ticket checkbox | A | B |
| --- | --- | --- |
| The control table holds on another machine's tab, including when out of contact. | Captured the changed cards online and Backlog and Your steps after disconnecting. Recheck offline questions and pulls, paired approvals, chat recovery, and Work approvals with populated rows in the build. | Same evidence and gaps. |
| Every action on ticket 3's list remains reachable on every screen. | Clicked ⋯, dismissed it with Escape, reopened it with Down, and entered the result draft with Return. Copy number put `harbor-3` on the private clipboard without opening the ticket. The full [action inventory](../docket-euh.3/actions-before.md) still needs a mouse and keyboard pass. | Same menu and clipboard checks. Opened `brief.md` and went back to the ticket. Opened the unpaired pull's ⋯ and saw the reason Approve is refused. The full action inventory still needs a pass. |
| A reader who hasn't seen the spec names each control kind in greyscale. | Shared local samples: [Backlog](design/grey-backlog.png), [List](design/grey-list.png), [Graph](design/grey-graph.png), [Review desk](design/grey-questions.png), and [project settings](design/grey-settings.png). Home and Triage are not on this baseline. No independent reader has taken the test. | Same local screens and gaps. |
| No pane has two filled buttons. | The pictured remote panes have at most one filled button. Repeated Accept and Done are unfilled. Other card states and local panes need the full audit. | Same. |
| The owner answers after a normal day. | Needs the chosen option installed for a normal day. | Same. |

The build still needs to verify one-click Backlog and Work approvals, no movement on press, hover, or focus, contrast across the three themes, and the planted check for controls drawn outside the shared kit. Keep the existing remote permissions: the Backlog fixture offers Bring back, not an extra approval or close route. The stub did not submit a step or change a pull request. No README change is proposed before the audit.
