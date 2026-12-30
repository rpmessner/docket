## Summary

Approval rows in Backlog and Work approvals lose their wall of filled buttons, as your pick A: one unfilled approval key, and a floating ⋯ menu beside the row for the rest.

```diff
 Backlog / Work approvals row
-  [Use epic approval] [Approve] [Close as stale]      stacked filled buttons
+  [Use epic approval]  ⋯                                one unfilled key
+                       └ Approve on its own · Copy number · ─ · Close as stale (red)
 Epic heading in Work approvals
-  [Close epic]
+  ⋯ └ Close epic (red, still asks first)
```

- The menu opens beside the row, upward near the bottom of the window, and the list doesn't move.
- An action that's refused is dimmed and says why; an action that doesn't apply is left out.
- Closing actions come last, in red, and keep the existing confirmation.
- Move to Backlog keeps its reason form.
- Approve all ready and the Backlog fold are unchanged.

Tickets: docket-euh.3
Design: docket-euh.3 docket-q-5d0d05bd8705ef8b bb290e256660bf483ff1648a873b94e37ddd1d72125933f29bfae2d0e10f6a74 A: a floating menu beside the row
Visual change: docket-euh.3/row-keys: one unfilled Approve or Use epic approval key per row; Bring back epic unfilled on the parked heading
Visual change: docket-euh.3/backlog-kept: Approve on its own, Copy number and Close as stale move into ⋯
Visual change: docket-euh.3/proposal-refusal: the menu says why approval is refused and offers Ask for a proposal
Visual change: docket-euh.3/work-awaiting: Move to Backlog moves into ⋯; its reason form stays
Visual change: docket-euh.3/work-approved: Move to Backlog and Remove Go move into ⋯, dimmed with a reason when refused
Visual change: docket-euh.3/close-confirm: Close epic moves behind ⋯; closing still asks first

## Try it

In Backlog, click Approve on one ticket. On a new ticket, Tab to ⋯, press Down to open it and Escape to close it. Press Down, then Enter, to reopen it and choose Keep in Backlog: the row stays in Backlog and loses its New badge.

## Evidence

Captured: 0f2ebb393cf44131e00dd5699196ead12af3e1aa f3239e63867c0c837afcb3046160007362e47294

All pairs are 1600 × 1000 light-theme captures from a private Sway session with a made-up Harbor project. Also checked: a narrow dark window for both lists, the reason form and the epic close confirmation.

| Change | Before | After |
| --- | --- | --- |
| docket-euh.3/row-keys | ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/row-keys/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/row-keys/build-after.png?raw=true) |
| docket-euh.3/backlog-kept | ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/backlog-kept/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/backlog-kept/build-after.png?raw=true) |
| docket-euh.3/proposal-refusal | ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/proposal-refusal/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/proposal-refusal/build-after.png?raw=true) |
| docket-euh.3/work-awaiting | ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/work-awaiting/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/work-awaiting/build-after.png?raw=true) |
| docket-euh.3/work-approved | ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/work-approved/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/work-approved/build-after.png?raw=true) |
| docket-euh.3/close-confirm | ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/close-confirm/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/close-confirm/build-after.png?raw=true) |

Two more states, the same in both options and not in the question:

- A new Backlog ticket's ⋯ has Keep in Backlog and Copy number: ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/backlog-new/build-before.png?raw=true) ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/backlog-new/build-after.png?raw=true)
- Keep in Backlog moves from a Work approvals row into ⋯: ![before](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/work-new/build-before.png?raw=true) ![after](https://github.com/rpmessner/docket/blob/30ea6ab99e261b1472e866223e040a90ca876429/docket-euh.3/work-new/build-after.png?raw=true)

- In the private session, one click saved an approval in each list, and Keep in Backlog saved by mouse and by keyboard. A keyboard regression test failed on main and passes here. Paired-machine rows were checked with simulated input, not a live paired host or a screen reader.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0; all 1,269 window tests passed.

- After merging #661, the row-menu button and its items moved onto the shared control kit that #661 requires, with no change to how they look or act. The History link and Backlog group titles in these pictures come from #661, on both sides.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Approval actions move into menus; what each action does doesn't change. Other window builds running now (links and folds #661, Home, status column, Do first) may conflict in shared control code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
