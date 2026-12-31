# Standalone Questions: two options

**A · Review desk layout.** Chat and ⋯ sit on the left, with the filled answer button on the right. The menu opens above ⋯, just as it does on the Review desk's selected question.

**B · Actions together.** The filled answer button, Chat and ⋯ sit together on the right. The menu opens below the footer, so the recommendation and draft stay readable.

**Pick B.** The wide Questions pane leaves a long gap between ⋯ and the filled button in A. B keeps the two ways to answer together and keeps the draft in view while the menu is open. A is the better choice if matching the Review desk's exact placement matters more.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-euh.8/answer-footer`: Show one filled Accept key. Chat becomes an icon next to ⋯. | [Empty answer](design/before-rest.png) | [Empty answer](design/A-rest.png) | [Empty answer](design/B-rest.png) |
| `docket-euh.8/typed-answer`: Send answer replaces Accept when you type. | [Draft](design/before-typed.png) | [Draft](design/A-typed.png) | [Draft](design/B-typed.png) |
| `docket-euh.8/other-answers`: Put Ask for more evidence and Not now in ⋯. Add Accept the recommendation while there is a draft. | [Inline, empty](design/before-rest.png) · [Inline, with draft](design/before-typed.png) | [Menu, empty](design/A-menu.png) · [Menu, with draft](design/A-typed-menu.png) | [Menu, empty](design/B-menu.png) · [Menu, with draft](design/B-typed-menu.png) |

All pictures are native 1600 × 1000 captures from private Sway, with the same dark theme, fictional Harbor ticket and 40% tickets / 60% decisions split. Before is `origin/main` at `6307c4ec`. All three use the normal Cargo `dev` profile. Current main has no ⋯ for these answers, so its menu comparisons show the inline keys.

| Ticket check | Design-round result |
| --- | --- |
| `docket ui send questions` opens the card with one filled answer key and ⋯. | Observed in both options. The rested card shows Accept; typing changes it to Send answer without moving the footer. |
| The other answers stay reachable. | Observed both menu states. Clicking ⋯ opens it; Escape closes it, and Down reopens it with focus still on ⋯. |
| Leave the Review desk and recorded answers alone. | Both options use the shared answer callbacks, and the existing Review desk route tests pass. The design round did not submit a standalone answer. The build should check recorded outcomes, Tab order, other question kinds and narrow or stacked cards. For B, check the menu near the bottom of the viewport. |
