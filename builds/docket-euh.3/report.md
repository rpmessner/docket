# Backlog and Work approvals row menus

Captured: eef5ea3dc9affd0b768b6accd80a50fbaab1678b 6baf169b07aeb3c7a1b6f7b501fb9edf1e6d901d

Option A keeps approval one click away and moves secondary actions into a floating ⋯ menu. It shows why blocked actions are unavailable, leaves out actions that don't apply, and keeps the existing reason form and close confirmations. Approve all ready and the Backlog fold are unchanged.

In Backlog, click Approve on one ticket. On a new ticket, Tab to ⋯, press Down to open it, then Escape to close it. Press Down and Enter to reopen the menu and choose Keep in Backlog. The row stays in Backlog and loses its New badge.

The full `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed, including all 1,269 window tests. `docket check` passed. In private Sway, one click saved an approval in each list. The synthetic Harbor fixture also saved Keep in Backlog by mouse and by keyboard. We checked paired rows with simulated input, not a live paired host or screen reader.

[Eight before/after pairs](evidence/manifest.json) use the same 1600 × 1000 window, light theme, and synthetic tickets. Also see the narrow dark [Backlog](evidence/narrow-backlog-after.png) and [Work approvals](evidence/narrow-work-after.png), the [reason form](evidence/work-awaiting-form-after.png), and the [epic close confirmation](evidence/close-epic-confirm-after.png). The [original action inventory](actions-before.md) lists the routes this build preserves.
