# docket-lqi.14 — partial: waiting for the owner's trackpad trace

M11 cannot finish until the trace exists. Per t1fx, this slice adds diagnostics and replay coverage only. It does not infer a swipe from scroll distance or change mouse, keyboard or Graph routing. Keep the ticket open.

`4adf7ae2bc97ffb5f346af21c023fcfdbafad66e` adds the macOS-only `DOCKET_TRACE_GESTURES=1` capture listeners in `crates/docket-platform/src/desktop/gestures.rs`, installed during paint in `crates/docket-window/src/view.rs`, plus history and Graph input tests and `docs/platform.md`. `8de654c82ebf12af22b28359cbc85f5aea8d5bcf` merges integration `7f8413e` cleanly. Worktree clean. No child terminals, Mac contact, windows or captures. No browser preview applies.

## Standards

Reviewed `e8a700d4fa678c1c11b7b86f750b441e4fdb7342...4adf7ae` and `7f8413e...8de654c` (same stable patch ID). No findings. OS selection stays inside the window feature of platform. No new lifecycle, dependency, unsafe code, lint exception or protected file change. `git diff --check` clean.

## Spec

One Important gap in M11, outside the agreed trace-only slice: native delivery and exclusive gesture ownership are unverified. The existing `Shell::travel` receives a Navigate down in window capture, not an identifiable swipe. A second synthetic down over Graph could still travel. Do not suppress all Navigate downs there: that breaks real mouse buttons.

Pinned registry `gpui_platform_macos-0.3.0/src/window.rs:183–189,3153` sends both `scrollWheel:` and `swipeWithEvent:` through `platform_input_from_native`. In `src/events.rs:224–231` only Ended with nonzero deltaX survives (positive Back, negative Forward); :234–248 emits one mouse down, click count 1, no source or gesture ID. Compare physical downs :154–177 and ups :180–200 (buttons 3/4). Scroll :269–274 folds MayBegin/Began into Started and all phases except those and Ended into Moved, including cancellation. :276–296 retains pixels/lines but not momentumPhase, setting or native event. Apple requires custom scrollers to check [isSwipeTrackingFromScrollEventsEnabled](https://developer.apple.com/documentation/appkit/nsevent/isswipetrackingfromscrolleventsenabled) before [tracking the scroll event](https://developer.apple.com/documentation/appkit/nsevent/trackswipeevent(options:dampenamountthresholdmin:max:usinghandler:)).

Interpret the trace against the owner's observed destinations:

- **Works as is:** each enabled completion outside competing content gives exactly one matching down and one available history step. No down on cancel, disabled, momentum or Graph/scroller input. Physical side buttons remain usable. Verify both ends, restoration and branching before closure.
- **Needs AppKit tracking in docket-platform:** enabled completions give only scroll and no travel. Use the system preference and tracker if a safe hook can supply the original NSEvent before dispatch and reserve the gesture for one recipient. A scroll trace alone does not prove that hook exists.
- **Needs upstream GPUI:** the pinned API lacks that hook for scroll-only delivery. Also escalate missing events, duplicates or stray Navigate downs during cancellation, disabled or content-owned input if source/ownership cannot be distinguished. Request native tracking or a safe hook and distinct, cancellable page events. A later mouse up cannot disambiguate at down time.

## Risk and evidence

No open regression finding. Listeners observe capture only, do not stop propagation and write only opt-in event metadata to stderr, not the journal. Synchronous stderr can affect timing when tracing. No persistence, wire or shared config change. Level 4 replay proof: before implementation, the trace grep failed (no `docket gesture: down Back`). With the logger enabled locally before applying the Mac guard, four focused replays passed and logged the three Back and three Forward downs, eight scroll samples, Graph and pinch input (`/tmp/docket-lqi14-trace.log`). Corrected the first fixture's expected wire tab from Board to Dashboard. Final Linux build with the variable set logged zero gesture lines. `cargo test --locked -p docket-window -- input_tests::history input_tests::graph_input` passed 20 tests. The replays characterize existing behavior, not a new fix: no-up travel, ends, scroll-only sequences assumed for cancellation/off, horizontal Graph pan and repeated returns after removing Go with only two original action records. They cannot toggle AppKit or establish hardware delivery.

Hosted Mac [first run](https://github.com/rpmessner/docket/actions/runs/49623375144) at `4adf7ae` passed 463 window tests. [Final run](https://github.com/rpmessner/docket/actions/runs/49624763813) at `8de654c` passed both builds, workspace compilation, platform, core, CLI and 464 offscreen window tests. Verified both logs include `ended_swipe_moves_one_visit_without_a_mouse_up`, `scroll_without_navigate_never_travels`, `graph_pan_follows_signed_pixels_including_momentum_without_travel` and `go_is_not_a_visit_and_history_does_not_replay_it` passing.

## Final Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 scripts/gate.sh` exited 0 before and after the requested merge. Final log `/tmp/docket-lqi14-final.log`; existing missing evidence/recommendation warnings. Main `docket check` valid, unrelated claim warning for docket-4bo.13.

```text
test result: ok. 464 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 110.74s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (814 tests, 0 expectations)
Ran 10 tests in 0.440s
OK
```

## Try it

Owner only: from the Mac checkout containing `8de654c`, do one isolated run with **System Settings → Trackpad → More Gestures → Swipe between pages** set to two fingers. Paste this block:

```sh
(
  set -eu
  trial=$(mktemp -d /tmp/docket-swipe.XXXXXXXX)
  export XDG_RUNTIME_DIR="$trial" XDG_CONFIG_HOME="$trial/config" XDG_DATA_HOME="$trial/data" XDG_STATE_HOME="$trial/state"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\nnotifications = false\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
  cargo build --locked -p docket-cli
  DOCKET_TRACE_GESTURES=1 target/debug/docket ui 2>"$trial/window.log"
  grep '^docket gesture:' "$trial/window.log" > "$trial/gestures.txt"
  echo "Send this file: $trial/gestures.txt"
)
```

Select the repo and click Board → Timeline → List. Pause two seconds between attempts. Over empty non-scrolling space beside the tabs, swipe Back twice, Back once more at the end, then Forward twice (expect Timeline, Board, Board, Timeline, List). Start Back, reverse and lift (stay on List). Pan horizontally over Graph with momentum and over a scrolling project strip (content only). Return to List, turn the setting off and repeat Back (stay on List). Check ⌘[ and ⌘] and mouse side buttons if available: expect restored selection/scroll. Go Back, visit a different tab and try Forward (no old branch). Do not submit an owner action. Restore the setting and close with ⌘W. Send the printed `gestures.txt` file to the coordinator with the observed tab sequence, any skipped attempts and whether Graph panned or navigated. Even an `enabled`-only file is useful.
