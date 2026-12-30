# Standalone Questions: main refresh

Merged #670 and #671. Remote question cards keep their right-aligned controls. Standalone Questions keeps the approved footer: Chat and ⋯ on the left, with Accept or Send answer on the right. The Review desk and answer records are unchanged.

To try it, run the branch build and send `docket ui send questions`. On a confirmation card, type a draft, open ⋯, then press Escape and Down. The menu reopens above ⋯ with Accept the recommendation, Ask for more evidence, and Not now.

| Change | Before | After |
| --- | --- | --- |
| Answer footer | [Inline buttons](evidence/r3-footer-before.png) | [One filled Accept button](evidence/r3-footer-after.png) |
| Typed answer | [Draft](evidence/r3-draft-before.png) | [Send answer replaces Accept](evidence/r3-draft-after.png) |
| Other answers | [Inline buttons](evidence/r3-footer-before.png) | [Menu at rest](evidence/r3-alternatives-after.png), [with draft](evidence/r3-alternatives-draft-after.png), [reopened by keyboard](evidence/r3-alternatives-draft-keyboard-after.png) |

[Evidence manifest](evidence/manifest.json). Both dev builds used fresh copies of the same fictional Harbor fixture at 1600 × 1000 in private Sway, with the same dark theme, isolated Herdr and forge stub. A keyboard check saved the recommendation rather than the draft. No scratch windows remain.

All 80 focused tests passed. The full `scripts/gate.sh` passed with three build jobs and three test threads, including all 1,289 window tests. The gate used a private `TMPDIR` under `/var/tmp` after `/tmp` hit its quota. `docket check` passed with tracker warnings and no errors.

Captured: 57b6eaf58054de4c4b24e371c99c32762b642eb3 2d46d356f4d0e65c2a35bb489ae7650065eb2e64
