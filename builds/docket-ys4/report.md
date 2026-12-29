# Park a whole epic: design round

**Recommend A · Board row.** It puts the full “Move to Backlog” label on the epic itself, where the owner already starts. The window shows what will move before anything changes. No ticket number or terminal is needed.

- **A · Board row:** Click “Move to Backlog” on the epic row and confirm directly beneath it.
- **B · Epic board header:** Open the epic, click the header action and confirm in a dialog over its lanes.
- **C · Epic menu:** Open the epic’s `⋯` menu and confirm beside the menu. The same entry could later fit List rows, the Graph epic breadcrumb or map, and Timeline cards.

**Smallest first release:** Ship A’s row action, counts, and Board Undo (the first three A pictures). Use the existing park cascade and require a safe whole-group Undo. Add the Backlog group restore next, then add other entry points only if useful. A real build still needs the owner’s pick.

## What existing parking and restore do

The scratch CLI parked Harbor departures and seven of its eight tickets, including both tickets marked building. It left Verify evening signage’s direct approval and the second epic untouched. The park path does not stop the running processes; the window needs to say so. These captures used fictional building status, not active Herdr terminals. The separately approved ticket stays on the Board under Outside epics while its parent is parked.

Plain `triage bring-back` did not restore the epic’s direct approval or reopen its children. Approving the epic reopened just the epic, then each parked child needed `triage bring-back` to inherit again. The group restore shown is proposed, not existing behavior. It needs to identify exactly which children this move parked, recheck their current state, and restore the eligible group together. It must not reopen independently parked or closed work or overwrite intervening decisions. The existing ticket approval-withdrawal path refuses building work, so reuse its receipt appearance, not that guard. A production Undo must preserve the before state and fail safely on a stale receipt; the throwaway UI only switches between scratch snapshots.

## Rendered critique

| Option | Finding | Decision |
| --- | --- | --- |
| A | Clearest starting point. The first mock shifted the count columns and put the confirm buttons too far from the copy. | Kept the counts aligned and capped the inline confirmation at 512 px. The extra row height is worth it for the urgent path. |
| B | The scrim and named dialog make the scope clear. At 658 px the title initially clipped in the header, weakening the link to the action. | Reserved room for the epic name and recaptured. Still takes another click from the Board. |
| C | The compact popup reads clearly, but the command itself is hidden one click deep. The popup covers part of the next row and wraps the separately approved line at both widths. | Kept the visible 32 px ellipsis and accessible “Epic actions” name; no text is lost. Useful for secondary surfaces, not the urgent entry point. |

The same checkmark receipt, Undo button and Backlog restore card are intentional across all three; choose by the first two columns. Native body type and primary button contrast held at both widths (about 7.8:1 dark and 7.4:1 light for primary labels). No brand rubric was present. The design pack covers hierarchy, composition, type, color, density, affordance and failure recovery. Keyboard focus, Escape and stale-write recovery belong in the real build; these are pointer mockups.

## Evidence and review

- Design pack: `builds/docket-ys4/evidence/design-pack.md`. Model check: TLC explored 9 states and 15 transitions; six invariants and no deadlocks. It checks the proposed flow, not real persistence.
- Captured the unedited `55b1b39a69c76835d2183edd9acc6d1a406de80d` window and the mock overlay on the same source snapshot in private headless Sway. Ran `scripts/park_epic_mock_capture.py` at both widths through action, confirmation, Undo, park again, and Backlog restore. The CLI fixture assertions above passed at both widths. `scripts/park_epic_mock_panels.py` produced 51 readable PNGs; reviewed the three final montages and state crops. No scratch window or compositor remains.
- Prototype-only commit `e6da08715836805e60873f58eb0d1d1639eb6386` on `design/docket-ys4-park-epic`, based on `ebdd0daba673438d93aeee15b92ad090c3724963`; clean worktree. No product gate for this design round. `cargo build --offline --locked -p docket-cli` passed for both current-main capture binaries, `cargo fmt --all --check` and Python byte-compilation passed, pinned-base `git diff --check` passed, and `docket check` found no record errors (existing warnings).
- **Standards:** `park_epic_mock.rs` declares one exhaustive machine and uses native controls and receipt row. Fixed redundant import and layout findings. No open Critical or Important findings in throwaway scope. Capture intentionally uses a private virtual-pointer helper and fixed fixture geometry.
- **Spec:** All four states and current comparisons are pictured at both widths. List, Graph and Timeline were inspected; only Board and the epic lanes are mocked. No implementation or browser check is in scope.
- **Risk:** There are no product changes to storage, wire, concurrency or shared configuration. The mock reads an alternate scratch projection for the parked Board; the actual CLI was probed separately. Exact group undo/restore and behavior when live build results arrive are unverified product work. No persistence behavior is claimed from the screenshots.
- Finished Herdr command terminals: `t5tv`, `t5v1`, `t5v9`, `t5vf`, `t5vk`, `t5vm`, `t5vq`, `t5vs`, `t5vy`, `t5w0`, `t5w2`, `t5w5`. No child agents.

## Question images

Owner question: `docket-q-d68ba376fed429a3`. Four shared befores first; then A, B and C in action, confirmation, Undo, bring-back order. The montages and single-width crops are supplemental, not additional question images.

Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back/menu.png?raw=true

## Montages

Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/montage/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/montage/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/montage/menu.png?raw=true

## Individual crops

Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-1198-dark/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-1198-dark/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-1198-dark/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-1198-dark/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-1198-dark/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-1198-dark/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-1198-dark/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-1198-dark/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-1198-dark/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-1198-dark/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-1198-dark/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-1198-dark/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-658-light/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-658-light/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/action-658-light/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-658-light/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-658-light/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/confirmation-658-light/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-658-light/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-658-light/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/undo-658-light/menu.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-658-light/row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-658-light/header.png?raw=true
Image: https://github.com/rpmessner/docket/blob/61cb10d2d1d56ac240168c8251d9eec64640f8a3/docket-ys4/bring-back-658-light/menu.png?raw=true
