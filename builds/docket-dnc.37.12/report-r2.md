# docket-dnc.37.12 — Round 2: divider with the right-hand ticket reader

Merged local `feat/docket-dnc.37.3-split-desk` at `8fceaa75fa0f95d07585b528f5f7e063c71180f4` into `feat/docket-dnc.37.12-drag-divider`. Merge commit `d7eae0f0e621aceb4bd058d50f9929cf0cdfa7ab`. Hook passed, clean worktree, no push or PR.

Try `target/debug/docket ui`, open a ticket from List and start dragging the divider. Escape restores the share and leaves the reading open. F6 then Left nudges the divider. Escape outside a drag closes the reading. Opening a ticket from Focus uses the remembered split; closing returns to Focus.

## Resolution

- `control.rs` reports the finder in `tickets`, the reading in `decisions` and the divider preference in `split_basis_points`.
- `view.rs` keeps both keyboard handlers. The first merged test left the divider at 600 instead of 650 after Escape. Reader Escape now yields during a drag, and List does not reclaim focus from the divider.
- Both `SplitReading` and `ReadingFromFocus` use the shared width calculation. Both layout entry points cancel any unfinished drag when hiding the split. Narrow and Focus do not replace the stored share.

## Scratch check

One silent workspace 15 window (PID 3021678), isolated runtime/config/state, alpha fixture and stub gh. A temporary scratch-only probe dispatched GPUI mouse events directly to that window, without moving the desktop pointer. The probe was removed before the gate; the normal CLI was rebuilt. At 1198 × 689, `SplitReading` kept `test-1.1` selected through press, drag from x=779 to x=620 and release. State changed from 6500 to 5175 basis points during motion and stayed there on release. The reading stayed visible and the Board, title, Close and Mark go controls fit. No real ticket actions.

[Open](evidence/r2-open.png) · [Press](evidence/r2-press.png) · [Held drag](evidence/r2-move.png) · [Released](evidence/r2-release.png) · [Narrow](evidence/r2-narrow.png) · [Reading from Focus](evidence/r2-from-focus.png)

At 800 px `ui send split 52` returned `NarrowReading` with the same ticket. Back at 1198 px, Close → Focus → select → Close → show decisions retained 5200 through `SplitTickets → Focused → ReadingFromFocus → Focused → SplitTickets`. On the hidden workspace `ui state` alone could reflect the previous viewport until the next draw; checked sizes after redraw. Closed PID 3021678; only PID 3002254 remained with runtime `/run/user/1000`, not the scratch runtime.

## Verification

- `cargo test -p docket-window --locked divider`: 10 passed, including new reader Escape/keyboard and Focus tests and the revised covered-question scroll test.
- `scripts/gate.sh`: exit 0, 140 window tests passed, 0 failed. `docket check`, normal CLI build and `git diff --check 8fceaa7...HEAD` passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (261 tests, 0 expectations)
Ran 10 tests in 0.280s
OK
```
