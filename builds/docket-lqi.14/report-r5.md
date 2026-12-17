# docket-lqi.14 — swipe history

`025e0252` corrects the tracker direction and routes three-finger swipes on remote tabs. `2c323352` adds the last-32 diagnostic and `docket ui --swipe-log`. Clean `fix/docket-lqi.14-swipe-mac` from `baa7f164`. No push, PR, child terminals, live windows or ticket changes.

## Try it

On the Mac with **Swipe with three fingers** selected, open a ticket in Docket. Swipe right with three fingers to go back one visit, then left to return. Two-finger scrolling over overflowing tabs should still move the tabs, not history.

**Mac coordinator only:** after normal use, run `docket ui --swipe-log` as the same user with the installed build and the same state environment. No setup or restart. `swipe phase=E Back` is a native Swipe delivered as Navigate. `scroll` shows phase, momentum, precise deltas, inversion, enabled flag, rejection reason or tracker call, and pending or final result. `no-root` means captured but not bubbled to history. Empty means no records available, not proof the setting is disabled. No owner trace, browser preview or walkthrough.

## Causes and evidence

- **Reversed two-finger direction.** At `baa7f164`, `crates/docket-platform/src/desktop/gestures.rs:257–260` sent +1 to Forward. At the newest visit Forward does nothing. WebKit `Source/WebKit/UIProcess/ViewGestureController.cpp:526–534,647–652` makes LTR Back the positive direction; `mac/ViewGestureControllerMac.mm:347–354` gives it [0,+1]. [AppKit](https://developer.apple.com/documentation/appkit/nsevent/trackswipeevent(options:dampenamountthresholdmin:max:usinghandler:)) already adjusts for scroll preference. The WebKit convention test failed `Some(Forward)` vs `Some(Back)` before the fix; now +1 Back and −1 Forward at `gestures.rs:338–341`. No distance heuristic.
- **Missing remote three-finger receiver.** Old `crates/docket-window/src/view.rs:447–453` returned before the only capture monitor at 500, so remote screens had scroll tracking but no Navigate handler. Reproduced in headless GPUI: Back stayed on Go instead of Questions. Now both roots install one monitor (`view.rs:452,501,524–555`), with one capture handler stopping propagation and calling either `history_move` or `travel`. Local Navigate already worked in the headless test. Neither finding proves which events the owner's device delivered.
- **Delivery and timing.** Pinned `gpui_platform_macos 0.3.0` `window.rs:182–189,3133–3153,3302–3305` registers both selectors and calls the input callback synchronously. `gpui 0.3.0` `window.rs:2582–2586,6658–6661,6744` immediately dispatches. `events.rs:269–296` maps MayBegin/Began to Started, precise scrollingDeltaX/Y to Pixels, otherwise Lines; it omits momentum and inversion. Docket recovers the live scroll from currentEvent (`gestures.rs:89–99,269–308`) and calls AppKit inside dispatch. Only travel is scheduled later (`machines/view.rs:324–357`). No evidence of deferred tracking or lost precision. No direct Began, zero/vertical Began, non-precise input, missing native event or momentum means no eligible tracker; these are intentional exclusions, not grounds to guess from later movement.
- **Routing.** GPUI `elements/div.rs:389–395,3455–3510` does not stop propagation for ordinary vertical scrolling. Board claims the horizontal Finished strip (`board.rs:657–661`), not the whole board. Graph pan (`graph.rs:617–625`), overflowing tabs (`view/strip.rs:258–277`) and the other horizontal overflow regions retain their claims. New Started/pixel regression armed the test page callback over overflowing tabs: tabs moved, selection and history stayed put. This passed before and after. Graph versus Timeline control and no owner action replay passed.
- **Settings and one travel.** Off: no OS Swipe and disabled tracker. Two fingers: direct eligible scroll only, with one completion latch (`gestures.rs:325–343`). Three fingers: `events.rs:224–248` emits exactly one Navigate down on Ended with nonzero deltaX, no up needed, independent of the scroll preference. Both: GPUI's mutually exclusive Swipe and ScrollWheel arms take different paths, with no synthetic Navigate from the tracker. `ended_swipe_moves_one_visit_without_a_mouse_up` checks indices 1,0,0,1,2,2 across three visits; the remote test checks both directions on work_mac. **Exactly one visit verified per delivered ended Swipe**, not hardware delivery. We rely on macOS to select the stream for each gesture, not a timer to suppress consecutive gestures. The enabled check calls the class property directly; prior r3 detail observed on and off. Neither its current value nor completion on this device can be proved on Linux. Cancellation, reversal, disabled, duplicate and incomplete callback tests passed.

## Review notes against baa7f164d3aaef690202f47cb241ff36400f7bc7

- Standards: fixed CLI length and test lint findings, reran gate. No lint exceptions, new gesture recognizer or dependency. AppKit stays in platform; existing history owns travel.
- Spec: fixed reversed sign and missing remote capture. No open Critical/Important findings. Physical delivery under all four preferences and macOS compilation remain for the coordinator's Mac build and normal owner use. A Swipe discarded before GPUI dispatch cannot appear in Docket's log.
- Risk: no wire, ticket or shared config changes. Additive CLI flag; reads without launching/focusing, rejects --machine. `desktop/swipes.rs` uses a bounded nonblocking queue and one writer, private atomic snapshot under Docket state, no identifiers, paths or input text in records. Tests cover 32-row eviction, delayed completion, mode 0600, absent log and CLI read. Best effort: saturation, shutdown or I/O failure can lose records; latest writing process owns the snapshot, not a cross-launch archive. No owner action replay.

## Final gate

Main checkout `docket check`: valid, zero errors, unrelated ticket warnings. `git diff baa7f164...HEAD --check` clean. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux. Full output `target/gate2.log` in this worktree. Existing CLI fixture printed missing evidence/recommendation warnings.

```text
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.05s
test result: ok. 622 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 146.74s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1047 tests, 0 expectations)
Ran 10 tests in 0.266s
OK
Ran 23 tests in 0.005s
OK
```
