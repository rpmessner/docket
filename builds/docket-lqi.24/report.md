## Summary

Tickets: docket-lqi.24

Candidate for the hosted Mac run: `fix/docket-lqi.24-mac-window-tests` at `ca9c4c6b3580b2faf5423acb1215d77d93d9905b`. Fast-forwarded integration through `56c085a`, then `d30ddee` (paths and shell fixtures) and `ca9c4c6` (rendering checks). Only window input tests changed. No visible change, test skips or new platform exclusions.

## Evidence

Before: Mac run 49947670288 failed 21 tests. Run 49948293427 repeated 20. Line numbers below refer to the first failure log in `.pi/` and the original panic sites. Linux probes reproduced those 20; the design-card cause remains provisional.

- **Test assumption: dark theme.** `divider_click_leaves_no_ring`, `divider_drag_only_changes_the_cursor_and_width`, `divider_hover_only_changes_the_cursor`, `divider_keyboard_ring_is_distinct_from_the_active_edge`, `divider_release_saves_width_without_leaving_a_ring` (631–662, divider.rs:276) and `panel_edges_follow_the_active_side_and_reader` (666–669, divider.rs:200) saw [20,72,168] at x=6 instead of [137,180,250]. `footer_ended_and_full` and `direct_footer` (693–699, kit/footer.rs:173) expected cdd6f4. Forcing light appearance on Linux reproduced all eight. Use the resolved window theme, keeping the exact divider pixels and existing footer tolerance.
- **Test assumption: bright text on dark paper.** `menu_cells_keep_the_ellipsis_before_the_shortcut` (723–724, menu.rs:229) found zero dots at width 300. Timeline `measure_cards` and `triage_column_layout` (728–734, timeline.rs:276) missed them in 397 and 281 px cells. Light mode reproduced all three. The menu crop showed three dots on a light highlight. The shared 1× scan now compares red-channel distance to text and paper, using the selected accent/wash for the menu. It still requires three separate short runs before a tall stroke, with all layout checks retained.
- **Test assumption: physical temp path.** `dock_actions`, `dock_contains_caption_and_tools`, `dock_keyboard_names`, `dock_windows` (673–689, dock.rs:121) failed with `prefix not found`. A symlinked TMPDIR reproduced all four; all five dock tests passed there after canonicalizing the root like production `open_target` (evidence.rs:452) before calling Viewer directly.
- **Test assumption: shell echo preserves JSON escapes.** `rail_close`, `rail_captures`, `rail_measure_cards` (703, 713, 718, input_tests.rs:118) had no pull row and a zero count. `rail_collapsed_subject` (708, selection.rs:126) lacked the selection key. Forcing escape expansion with `echo -e` reproduced all four: literal newlines in the JSON string invalidate the sample. `printf '%s'` preserves it.
- **Test assumption: mv on isolated PATH.** `filing_terminal_resumes_during_send` (738–739, wake.rs:696) recorded two idle refusals. The fixture allows the stub dir and /usr/bin only. Making mv unavailable reproduced both refusals. Use /bin/mv and fail on move error. Same exact idle-refusal then working-send assertion, no delay changes.
- **Probable test assumption: matching frames.** `design_card_at_both_widths` (625–626, colours.rs:36) missed c5cfe1 inside the recommendation at (821,273), but passed in the second run. The bounds came from the pinned Geist window while `shot` created another app (desktop.rs:210). Could not reproduce even with a different snapshot font. Now read both exact RGB values from one frame of the input window at both widths. This removes the mismatch opportunity, not proof of the flake's cause.

After: 69 focused tests passed with forced light appearance and 69 passed normally. Temporary probes removed. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 on Linux after integration; `.pi/gate2.log`:

```text
test result: ok. 592 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (989 tests, 0 expectations)
Ran 10 tests ... OK
Ran 7 tests ... OK
```

`docket check` valid with existing tracker warnings. Clean worktree. No scratch terminals or live windows. No Try it: offscreen tests only.

## Merge Danger

**Door:** two-way. **Blast Radius:** tests. The coordinator still needs to run `macos.yml` with `full=true`, especially to check native glyph rasterization and the intermittent card. No evidence so far of a product difference requiring a code change.

## Review notes

Reviewed the window diff from `8f5b4ea9c32f4f5dcefb4f9b35b6f13dbbd1390c` in-session. Excluded integration PRs #269 and #270 from attribution and review; both are in the gated tree.

- Standards: removed an unnecessary qualification caught by the first Clippy run and reran the gate. No open findings.
- Spec: all 21 accounted for. No assertions dropped; changed the ink classifier, not the three-dot requirement. Hosted result outstanding.
- Risk: no production, persistence, API, config or concurrency changes in these commits. Shared fixture consumers passed the full Linux suite. No Critical or Important findings. Ready for hosted verification, not claiming a Mac pass.
