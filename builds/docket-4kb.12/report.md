# docket-4kb.12 — mockups only

Recommend **panels**. It separates the work areas and marks the active side without making the header and footer look like two more places to work. **panels-inset** also frames those bars on a darker background. Both keep tabs inside the frame and the 8 px resize target centered at the existing split. No product build, Try it, publication or merge. No scratch terminals or desktop windows.

## Design pack

Data: skipped, no schema changes. State: skipped, no new states or events. Flows: skipped, neither data nor state changes. UI: from `view.rs`, `view/panes.rs`, `divider.rs` and `desk.rs` at 5480181. The border reflects the active layout side (`SplitTickets` vs `SplitDecisions`, reader on right), not a new focus tracker. The fixture selects List then Questions and asserts the side before rendering. Not a verification of every child keyboard focus path.

Both options: 9 px corners, 1 px border, 6 px outer inset, 8 px between panes. Theme: active accent #89b4fa, inactive border #45475a, body #1e1e2e, chrome #161622; inset uses well #101019 behind the panels. Narrow has a single frame around both tab rows. Wide keeps the existing 65% split. At 658, usable width 658 → 644 (−14). At 1198, Tickets 779 → 767 (−12), Decisions 418 → 407 (−11 as the old divider took 1). Both lose 6 outside + 4 half-gap + 2 borders before crediting that pixel. The 548/300 split limits therefore leave 536/288 inner pixels. Heights vary by 14 px for panels and 26 px for inset vs today to hold the scroll viewport constant.

## Evidence

Folder `~/dev/utils/docket-panesround/.pi/design/docket-4kb.12/`. All six local blob IDs match the coordinator's pr-assets commit. Separate today-658.png and today-1198.png in their width folders are local only. Each option covers both changes, Tickets first then Decisions at 1198.

### panels — panes-658
Image: https://github.com/rpmessner/docket/blob/edb4a9b87d033f9e091a2a056090c59690931c02/docket-4kb.12/panes-658/panels.png?raw=true

### panels — panes-1198
Image: https://github.com/rpmessner/docket/blob/edb4a9b87d033f9e091a2a056090c59690931c02/docket-4kb.12/panes-1198/panels.png?raw=true
Image: https://github.com/rpmessner/docket/blob/edb4a9b87d033f9e091a2a056090c59690931c02/docket-4kb.12/panes-1198/panels-decisions-focused.png?raw=true

### panels-inset — panes-658
Image: https://github.com/rpmessner/docket/blob/edb4a9b87d033f9e091a2a056090c59690931c02/docket-4kb.12/panes-658/panels-inset.png?raw=true

### panels-inset — panes-1198
Image: https://github.com/rpmessner/docket/blob/edb4a9b87d033f9e091a2a056090c59690931c02/docket-4kb.12/panes-1198/panels-inset.png?raw=true
Image: https://github.com/rpmessner/docket/blob/edb4a9b87d033f9e091a2a056090c59690931c02/docket-4kb.12/panes-1198/panels-inset-decisions-focused.png?raw=true

## Checks and review

Real GPUI offscreen `Shell::shot` at 1×, 36 entries across six epics, 160-character title, 90-character epic and docket-dnc.37.17. Inspected all eight final PNGs at full size. Composition: balance and grouping pass; distinct active edge, quieter secondary area. Rhythm/spacing: initial captures cut through the last row (major); adjusted capture heights to end between rows. No overlapping controls, clipped glyphs or escaping text seen in final pictures; long labels use List's ellipses. Pixel check: narrow borders x=6/651, wide x=6/774 and 783/1191 at y=400. Across all four wide captures x=775–782, y=70–759 contained only the appropriate background; border colours swapped on focus.

Standards: fixed prototype lint findings (width subtraction, fixture writes, long functions), restricted capture names. No protected changes. Spec: the pictured states pass inspection; divider tests passed. Both options ran `cargo test -p docket-window --locked -- narrow overflow divider decision_card_titles list_sign_geometry measure_cards`: **28 passed, 3 failed each**. Open for the real build, not changes to pane contents in this round:

- `input_tests::list_sign::list_sign_geometry`: first text starts at 57 instead of 50, exactly the 6 px margin plus border. Existing absolute-coordinate expectation.
- `input_tests::card_titles::decision_card_titles`: Pull title reaches x=1167.9622 outside the reduced slot ending at 1167. Refit ellipsis to inner width.
- `input_tests::pane_pulls::timeline::measure_cards`: at 520 the track ends at x=499 vs card edge 497. Timeline still budgets from the pre-frame width. Separate inner content width from divider position in implementation.

Risk: no persistence, wire, shared config, public API or concurrency change. Don't ship the prototype. Full gate ran before the waiver; after lint fixes it stopped in docket-window: `FAILED. 456 passed; 24 failed; 1 ignored`, exit 101. Other failures include pull interactions, timeline, reader, grouped finders, compact board and decision strip; not all diagnosed. Log `.pi/design/gate.log` in throwaway worktree. `docket check` valid with unrelated claimed-ticket warnings. Local throwaway commits 830de649eab5e09a3be7c28b0b178f3d6cff00bc and 8ef99ebd15279ac4f136a75c1062fb112a3ec98b. Next: owner pick, then a separate implementation with minimum-width and focus verification.
