# Triage replaces Timeline

Captured: 5260beff53668fa7878947cecedd543758a5cdaa a51523b26813f23b5759e5eb26c1b99790b9c43f

Timeline is gone locally and on other machines; saved Timeline views open on Triage. The selected card’s ⋯ opens above Do first, Pause and the order arrows. It offers Move to Backlog and Close as stale. Remote Triage stays read-only, remote Home stays in place, and `docket triage` retains all its actions. The README now explains Triage and Pause.

Undo restores approved work only while the receipt is valid. Direct approvals use the Approved withdrawal guard (epic parking retains its group receipt); an owner message grant is never replayed. Inherited work can be restored while its epic approval applies. **One departure from “with Undo”:** moving unapproved work to Backlog offers no Undo, and undoing its stale close moves it into Backlog rather than reopening it. Both receipts explain what happens. This keeps the [approval rule](../../docs/specs/docket.md) against reopening work without Go.

**Try it:** Open Triage, select an approved card and choose ⋯ → Move to Backlog or Close as stale. Confirm, then click Undo on the same strip. Check another machine’s tab for Home and read-only Triage without Timeline.

**Verified:** Private Sway at 1600×1000, light theme, same fictional Harbor data, Herdr and forge for both dev builds. The three local after pictures match approved option A pixel for pixel. [Before/after manifest](evidence/manifest.json) · [Unapproved close](evidence/unapproved-close-receipt-after.png) · [Unapproved park](evidence/unapproved-park-receipt-after.png). Reproduced the missing direct-approval Undo on base and restored Go through that same action on head. Focused window tests pass for both operations across direct, inherited and unapproved work, including message grants and saved views. `docket check` reported no errors. Full `scripts/gate.sh` passed with three build jobs and three test threads (2,833 workspace Rust tests; one optional Mac script test skipped).
