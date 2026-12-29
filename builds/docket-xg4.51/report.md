# docket-xg4.51 design round report

## Option: epic-word (the only option)
When the epic title no longer fits on the footer row, the button reads "Focus epic coordinator" / "Start epic coordinator". The full title stays in the tooltip. No ellipsis, no doubled spaces. Nothing changes where the title already fits (1198 px), so no wide pictures.

The footer only shows the word when the row still fits on one line. When even "Focus epic coordinator" can't share the row with the repo button, the existing stacked footer takes over and shows the full title on its own line (never an ellipsis).

## Findings (made-up long titles: "Search archived projects across every remote workspace", "Review notifications and quiet hours for shared workspaces")
- 600 px, Focus: unchanged. The footer already stacks and shows the full title. Picture is there to show nothing regresses.
- 620 px, Focus: before "Focus S… coordinator". After, the row cannot fit the word beside the repo button and the stalled chip, so it stacks and shows the full title.
- 620 px, Start: before "Start R… coordinator". After "Start epic coordinator" inline.
- 658 px, Focus and Start (light): before "Focus Search… coordinator" / "Start Review n… coordinator" (doubled spaces around the ellipsis). After "Focus epic coordinator" / "Start epic coordinator" inline.
- Only one option: the other ways to shorten (drop "coordinator", shrink the title further) either keep the ellipsis or leave "Focus epic" ambiguous next to "Focus repo coordinator + chat". Not pictured.
- Trade-off: the word "epic" hides which epic the button is for at 620-660 px; the tooltip and the selected epic card above carry it.

## Pictures (`.pi/design/docket-xg4.51/<change>/`, each with before.png and epic-word.png)
- focus-600-dark (unchanged, stacked)
- focus-620-dark
- focus-658-light
- start-620-dark
- start-658-light

Captured with the repo's native headless GPUI renderer (isolated test, made-up data, no owner window). Prototype commit on this throwaway branch only; no gate.

## Images
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/focus-600-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/focus-600-dark/epic-word.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/focus-620-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/focus-620-dark/epic-word.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/focus-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/focus-658-light/epic-word.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/start-620-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/start-620-dark/epic-word.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/start-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de0df0fd852e2fd6cab9d074cd123961fc045eb7/docket-xg4.51/start-658-light/epic-word.png?raw=true
