# Standalone Questions build

Standalone Questions now uses the approved Review desk footer. Chat and ⋯ sit on the left. Accept sits on the right and changes to Send answer when you type. The menu opens above ⋯ and stays inside the card at the narrowest split. Answer records and the Review desk are unchanged.

Try `docket ui send questions` with the branch build running. On a confirmation card, type a draft and open ⋯. Look for Accept the recommendation, Ask for more evidence, and Not now. Press Escape to close it or Down to reopen it.

| Change | Before | After |
| --- | --- | --- |
| Answer footer | [Before](evidence/footer-before.png) | [One filled Accept button](evidence/footer-after.png) |
| Typed answer | [Before](evidence/draft-before.png) | [Send answer replaces Accept](evidence/draft-after.png) |
| Other answers | [Inline buttons](evidence/footer-before.png) | [Menu at rest](evidence/alternatives-after.png) · [Menu with draft](evidence/alternatives-draft-after.png) |

[Evidence manifest](evidence/manifest.json). Both sides use the normal Cargo dev profile, the same fictional Harbor data, and the same isolated Herdr and forge stub in private Sway at 1600 × 1000. In the native window, I reopened the menu from the keyboard and confirmed that Docket saved the recommendation, not the draft. No scratch windows remain.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed, including all 1,280 window tests. The focused tests checked the wide and narrow splits, the stacked layout, Tab order, and the saved answer outcomes. `docket check` passed with existing tracker warnings.

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 4199d487eaa94c7c0e36f96c9bdc66795cbd8997
