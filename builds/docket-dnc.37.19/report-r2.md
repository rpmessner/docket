# Decisions tab strip · docket-dnc.37.19

**Ready for coordinator review.** `fix/docket-dnc.37.19-tab-row` is clean at `1d7f042f07e3f00e2ccff60b3b02db78192d2072`. No push or PR.

The strip keeps the normal 13 px labels and row height. It measures the rendered buttons and shows a contiguous set of whole tabs. Wheel, drag and chevrons move the strip without selecting a tab. Opening, changing selection or resizing reveals the selected tab. When you scroll it away, its chevron takes the selection color and underline. Hidden counts exclude Answered, omit zero and show 99+ above 99.

## Captures

Headless GPUI `Shell::shot` at 2×, cropped to Decisions. Fixture: 1 question, 6 steps, 1 pull request, 3 Go, 1 answered.

**300 px.** Right dot = 1 pull + 3 Go. Answered adds nothing.

![300](strip-300.png)

**300 px, one click right.** Questions remains selected offscreen. Both controls take room, so only Your steps fits here. The next click advances to Pull requests.

![300 scrolled](strip-scrolled-300.png)

**300 px, Answered selected.** Left dot = 1 question + 6 steps + 1 pull.

![300 last](strip-last-300.png)

**490 px.** All five fit without controls.

![490](strip-490.png)

**658 px.** Same buttons and spacing.

![658](strip-658.png)

## Verification

- Before the fix, `decision_strip_keeps_font_and_height_during_resize` failed at 489 px: actual 12 px, expected 13. It now drags through 491, 490, 489 and 300 and checks the inherited font, tab bounds and strip height.
- Rendered tests cover the pending sums, edge clicks, active-side indicator, horizontal wheel, pointer drag, resize after scrolling and Alt-Left/Right history revealing hidden tabs. Unit tests cover the cap and gesture table. Existing tests reach overflowed tabs through rendered chevrons.
- Reproduce captures with `DOCKET_STEP_SHOTS=<empty-absolute-directory> cargo test -p docket-window --locked steps::decision_strip`. Native mouse and trackpad feel not tested by hand. No scratch window remains.
- `docket check` valid (existing stale Go mark on closed `docket-b1n`); `git diff --check a3e2d8a...HEAD` clean. `scripts/gate.sh` exit 0 after both base merges, including 237 window tests. Tail:

```text
test tests::platform_names_stay_in_platform ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

text guard ok (393 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.276s

OK
```

## Review and commits

- Standards: no blocking findings. `view/strip.rs` reuses the existing tab, group and badge components. The repo switcher’s free-pixel scroll would cut tabs, so the strip uses discrete offsets and a `docket_fsm` drag table. Snapshots copy the offset. No guard or lint changes.
- Spec: no blocking findings against the revised selection rule. `docs/specs/docket.md` records it. No prototype switch, B or C remains. The repo switcher changes are upstream only.
- `a823062` supplied ticket; `6b8d552` merge base through docket-do0; `71f29cd` implementation, spec and tests; `1d7f042` merge `a3e2d8a` through docket-ir2. The only conflict was adjacent module declarations in `view.rs`; kept both `requests` and `strip`. Hooks passed after staging the resolved file separately as instructed.
