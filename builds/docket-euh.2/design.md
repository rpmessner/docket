# Links and folds: two options

**A · Inline arrows.** Links show a directional arrow and underline on hover. Backlog puts the fold arrow beside the epic name, where you start reading.

**B · Underlined links.** Links keep their underline. Backlog puts the fold arrow at the far edge of the heading, where you can scan it down the list.

**Pick A.** The fold arrow stays next to the name even when the Backlog pane is wide. An underlined History is easier to spot in B, but the queue menu then has six underlines competing for attention. In A the arrows still distinguish links from plain text, and the raised approval buttons stay the strongest controls.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-euh.2/desk-links` — History and Results drop their boxes and point forward. Open decisions uses the same style in History. | [Desk](design/before-review.png) · [History](design/before-history.png) | [Desk](design/A-review.png) · [History](design/A-history.png) | [Desk](design/B-review.png) · [History](design/B-history.png) |
| `docket-euh.2/queue-links` — All decisions and the other destinations in the menu gain arrows. The dropdown that opens the menu keeps its down arrow. | [Queue menu](design/before-queue-menu.png) | [Queue menu](design/A-queue-menu.png) | [Queue menu](design/B-queue-menu.png) |
| `docket-euh.2/back-link` — The Results screen’s return to All decisions keeps its left arrow and drops the box. | [Results](design/before-results-back.png) | [Results](design/A-results-back.png) | [Results](design/B-results-back.png) |
| `docket-euh.2/browser-link` — Open on GitHub keeps ↗, drops the box, and leaves the pull request actions alone. | [Pull request](design/before-github.png) | [Pull request](design/A-github.png) | [Pull request](design/B-github.png) |
| `docket-euh.2/backlog-fold` — The whole heading folds the list. A down arrow means open; a right arrow means folded. An epic’s separate Bring back action stays a button. | [Open](design/before-backlog-open.png) · [Folded](design/before-backlog-folded.png) | [Open](design/A-backlog-open.png) · [Folded](design/A-backlog-folded.png) | [Open](design/B-backlog-open.png) · [Folded](design/B-backlog-folded.png) |
| `docket-euh.2/show-more-fold` — Show all / Show fewer uses a down / up arrow instead of looking like a link to another screen. A leads with the arrow; B trails with it. | [Show all](design/before-show-more.png) · [Show fewer](design/before-show-fewer.png) | [Show all](design/A-show-more.png) · [Show fewer](design/A-show-fewer.png) | [Show all](design/B-show-more.png) · [Show fewer](design/B-show-fewer.png) |

All pictures are 1600 × 900 native light-theme captures from private Sway, with example harbour tickets and a fake pull request. Before is main at `6d5667c9` (#647). Neither option changes destinations, navigation history, tabs, filters, or action buttons such as Focus and Approve.

This round picks a look, not an implementation. The build still needs the complete per-screen inventory, keyboard and expanded-state checks, and the planted-example check for controls drawn outside the shared kit. Use the same rule on Home and Triage if they have landed by then.
