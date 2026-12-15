# docket-4kb.12 — Panels, inset

## Summary

Tickets: docket-4kb.12

Design: docket-4kb.12 docket-q-88f14855264c60f3 ed1fbbc2fe043d29211f5d61ea7d3258a895a32bae614ee465a8d203f9b3cdae Panels, inset

Visual change: docket-4kb.12/panes-658: One active panel encloses both tab rows; top bar and footer have quiet borders.

Visual change: docket-4kb.12/panes-1198: Two panels flank the 8 px drag target. The blue edge follows the active layout side, including the reader on the right.

Commit `03184972967f08e1f7f6f4c88d7d39af46e0259b`, branch `feat/docket-4kb.12-panels-inset`, clean. `git merge origin/feat/docket-dnc.37.3-split-desk` returned Already up to date. No push, PR, ticket close or install.

## Evidence

Captured: 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c 03184972967f08e1f7f6f4c88d7d39af46e0259b

Whole-window GPUI offscreen PNGs under `/home/rpmessner/dev/utils/docket/builds/docket-4kb.12/evidence/`:

- `panes-658/{before,after}.png` — 658×801 → 658×827.
- `panes-1198/{before,after}.png` — 1198×802 → 1198×828.

Used the round's same temporary fixture on both builds: 36 made-up railway tickets, six epics, same question and list. Generated question IDs vary per run. Like the pick, after is 26 px taller to preserve the scroll viewport. Extra focus check: `/home/rpmessner/dev/utils/docket-panels/.pi/design/docket-4kb.12/panes-1198/panels-inset-decisions-focused.png`. No scratch terminals, desktop windows or child agents.

**Differences from the selected images:** Both widths already have the merged Rail controls on this base. Status filters are grouped with colored dots and tinted fills, Priority is filled blue, and Sort by starts farther right. The control row is taller: list text starts 8 px lower and there is 8 px less empty space below the last row. Compared the list pixels after shifting by 8 px: identical across the measured 478 px of rows. Both 1198 images also differ in the generated question ID. No other visible differences found. Borders at x=6/651 narrow and 6/774, 783/1191 wide; the latter swapped #89b4fa and #45475a on Questions. Every pixel x=775–782, y=70–759 was #101019 in both wide images.

**UX critique, composition:** Balance pass: the wider list and secondary card remain distinct. Whitespace pass: the gap is clear, the outer edges align and the last row clears the frame. Rhythm pass: consistent row spacing and repeated corner shape. Grouping pass: the narrow tab rows share one boundary, and the active side stands out from the framed chrome. No fixes outstanding.

## Implementation and regressions

`theme.rs` supplies the 9 px corners, 1 px edge, 6 px inset, 8 px gap and palette. `desk.rs` separates the viewport split from inner budgets: 644 at 658; 767/407 at 1198; 536 and 288 at the respective clamps. `divider.rs` keeps drag, keyboard and persistence in viewport coordinates. F6 uses the Rail focus ring with a foreground edge, not a second plain blue panel edge.

- Timeline was computing its axis from the old pane width. It and Graph/Board map callers now receive inner width. The Decisions strip now measures against its own inner width. In the first window run, unavailable Pull requests and Work approvals tabs accounted for the interaction failures, not a change to approvals. Trailing tabs trade padding for whole tabs when this avoids scrolling. The pending count test passes unchanged.
- The header reclaims gutter space before hiding projects; the footer uses the inner breakpoint. Design cards/grid and Answered use the Decisions budget. Tight grid pictures budget 80 rather than 82 px. Reader gutters reclaim 6 px each in split mode so status and both actions still fit at default width and stack at minimum.
- GPUI estimates truncation before shaping the mixed mono number and UI title. The collapsed pull reserves an em per line inside the slot. At 1000 with a 99% share, the old glyph endpoint exceeded the slot; the unchanged per-character bound now passes, also at 1198/99%. No ellipsis tolerance added. Extended title and List measurements for 520, 658, 1198 and the split extremes with `docket-dnc.37.17` and 160-character titles.
- Absolute expectations moved: List title/meta and compact reveal x=50→57, right-anchored sign/columns −7; grouped finder x=16→23; Board x=19→26 and top limit +13; footer bounds −6; Timeline reported inner widths 644/816/1186 instead of viewport shares 658/830/1198. Two scroll inputs changed, not their assertions: reader −60→−86 to clear the footer, epic map −1200→−960 so the link stays in the shortened visible area. No interaction checks removed.

## Review and verification

Reviewed `git diff 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c...HEAD` in this session (22 files under `crates/docket-window/src/`).

1. Standards: fixed function-length and naming warnings, centralized decoration and arithmetic. No lint exceptions, protected files or new state machine. No open findings.
2. Spec: fixed the overflow, strip, reader and coordinate issues above. Initial frame test failed on the old body color at x=6; final pixels verify List, Questions and reader, the blank gap and separate divider focus. No open Critical/Important findings.
3. Risk: the safety fact is that the stored share and drag origin still describe the viewport, not the smaller content box. Level 4 proof: `divider_remembers_share_and_double_click_resets_it ... ok`, `split_commands_preserve_the_preference_when_clamped ... ok`, `divider_drag_clamps_live_and_cancel_restores_start ... ok`. No persistence format, wire, public API, shared config or concurrency changes. Cheapest recheck: `cargo test -p docket-window --locked divider`.

`docket check` in main: valid, no errors, one warning. Focused run 31 passed. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` **exit 0**, including all narrow/overflow tests. Full local log: `.pi/checked/gate.log`. Final window and guard output:

```text
test result: ok. 503 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 137.29s
text guard ok (880 tests, 0 expectations)
Ran 10 tests in 0.272s
OK
```

## Not verified

No live desktop, non-default display scale or exhaustive font/theme sweep. The active layout is not a keyboard focus tracker: `view.rs::reader_keys` can return focus to List search while the reader has the blue right border. The coordinator identified this as reader work (4kb.11); left that function alone. Only the coordinator's integration and owner trial remain.

## Try it

Native GPUI, not a web app. No preview unit, URL, database, browser seed, walkthrough JSON, recording or video. After the coordinator launches this build, open List at 1198 px. Select Questions, then open a ticket: the right side should have the bright edge. Drag the gap both ways; double-click resets it. F6 and the arrow keys should show a distinct light ring and resize the split. At 658 px switch Tickets/Decisions: expect one blue panel around both tab rows, with the header and footer aligned to it. Check long titles end inside their own column with an ellipsis.