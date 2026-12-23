# Design report: Board card title spacing

**Recommend Copy beside the reason.** Both mockups remove the blank row, but this option keeps the ID on `atlas-1.8` aligned with the IDs on its neighboring cards. The reason loses some horizontal room to the Copy button. `Slot wait` still fits on one line in the fixture.

## What caused the gap

On base `29730edbf4c0191cd17c404208c147a63857b16d`, the 658 px light Board still leaves a blank row on `atlas-1.8`. The 1198 px dark Board does not. Hover on the narrow card reveals **Copy number** in that row. `Theme::card_number` adds `number::beside_number` as a separate child of the wrapping header when `Card::compact` contains a label that does not start with the ticket ID. The capacity wait supplies such a label. The 32 px button does not fit beside the ID at this width. `RailNumber` hides it with opacity, so the wrapped row stays. Cards without that Copy child do not reserve the row.

`atlas-1.4` no longer has the gap. Commit `0dba43e4` changed the Stalled display to clear `card.compact` when it sets the Stalled reason, so this card no longer gets that Copy child. Neither mockup changes that behavior, card text, marks, or lanes.

## Pictures and option mapping

Folder: `~/dev/utils/docket-xg4.43-card-gap/.pi/design/docket-xg4.43/`.
[Design pack](evidence/design-pack.md). Each crop shows `atlas-1.8`, `atlas-1.3`, and `atlas-1.4`. For each option, the changes are **658 light at rest**, **658 light with Copy revealed**, and **1198 dark at rest** (wide comparison).

- **Copy beside the marks.** Copy moves into the top row. The taller row holds the 32 px target without sticking out of the card. The `atlas-1.8` ID sits **13 px lower** than its neighbors at rest. That offset is a deliberate consequence of the in-row placement shown here, not a capture slip. Avoiding it would require a different placement or target geometry. This option leaves the full line for the reason.
- **Copy beside the reason.** Copy moves to the right of `Slot wait`. The ID stays level with the IDs on the neighboring cards, and the title follows at normal spacing. The reason row reserves room for Copy without overlapping the title. Longer reasons have less room to wrap.
- **Wide comparison.** Neither option changes the 1198 px layout. The only RGB differences in the wide crops are inside the animated Building ring.

Evidence order: the before and after for each change under **Copy beside the marks**, then the three afters under **Copy beside the reason**, reusing the same befores.

Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/board-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/board-658-light/beside-marks.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/copy-revealed-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/copy-revealed-658-light/beside-marks.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/board-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/board-1198-dark/beside-marks.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/board-658-light/beside-reason.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/copy-revealed-658-light/beside-reason.png?raw=true
Image: https://github.com/rpmessner/docket/blob/4f0490e40bc136239d77acdd4c701e406576f537/docket-xg4.43/board-1198-dark/beside-reason.png?raw=true

## Verification and review

- Native captures used the same fictional Atlas fixture and checked the running window's PID, Board, dimensions, and embedded source SHA. All nine published blobs match the local crops. All private Sway and Docket processes exited. The only Docket client on Hyprland used the normal runtime. No test agents were started.
- The scratch probe `python3 .pi/scratch/check-gap.py .pi/scratch/frames before` failed only on `atlas-1.8` at 658 px, with 34 blank pixels. The same command with `beside-marks` or `beside-reason` passed on the pinned prototype, with 12 blank pixels on `atlas-1.8` and 10–12 on all other cards. Clicking each moved button copied `atlas-1.8` without opening the card.
- **Standards.** No open Critical or Important findings. The prototype reuses `beside_number` and limits the change to Board layout. Review caught a missing fallback for cards without a visible reason and a button overlapping the last title line in the first reason-side draft. Both were corrected. The environment switch is throwaway and must not ship.
- **Spec.** No open Critical or Important findings. The pictures show before and both placements at both widths, with hover evidence at the narrow width. Keyboard focus, forced colors, and other fixtures were not checked. The production build still needs a rendered regression test and checks for long IDs and reasons.
- **Risk.** No changes to persistence, wire formats, public APIs, shared configuration, or concurrency. The new button location changes the card's layout, not the Copy action. The native clipboard probe verifies that distinction for both options.

## Commit and gate

Throwaway prototype only: `fb0b97616ddd9a0cae1303d07a4b4c9d82ac8942`. Nothing pushed, merged, or installed by the build worker. No gate listed for the design round. The pinned `cargo build --locked -p docket-cli`, `cargo fmt --all --check`, and `git diff --check 29730edb...HEAD` passed. `docket check` in the main checkout returned `valid: true`, no errors, and 51 tracker warnings.

Herdr build terminals `t6bc`, `t6bm`, `t6by`, `t6c3`, `t6c9`, and `t6cb` exited. Next step: owner picks a pictured option before implementation.
