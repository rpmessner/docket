# docket-tn7 design round: one more pass before the pin

Reviewed all 12. Both options read clearly. Fix these before I pin:

1. **No component sheets.** `cards-1198` stacks a question card, a step and a pull request card on one made-up page, and the footer states sheet does the same; the brief allows only real whole windows. Show each where it really lives: the Questions tab with the card, Your steps with the step, Pull requests with the card (three changes, `question-1198`, `step-1198`, `pull-1198`, one file per option each), and the starting / open / cannot-start states in the real footer or inline, as that option would. Stay within 16 images total (drop `today` where nothing changes, say so).
2. **Realistic boards.** The reader pictures show one epic with one ticket. Use the existing `board_lanes::sample`-style fixture: six epics, thirty or more tickets, two long epic titles.
3. **Window size.** Use the usual capture heights (the other rounds use 1200 or less); 1540-tall windows are not what the owner sees.
4. Recheck overlap at full size and send `[docket-tn7 images]` again.
