# docket-el0: macOS Dock badge

## What changed

On macOS, docket sets `NSApplication.dockTile.badgeLabel` on the main thread. The label is absent at zero, numeric through 99, and `99+` at 100 or more. The window observes model notifications rather than paints or activation, so a background refresh can update the badge. Linux registers no badge observer. There is no separate Command-Tab mechanism.

PR #451 (`docket-d9w`) was not on this build's base. The badge sums `Shell::all_counts()` with `usize::saturating_add`, the same expression that PR #451 uses for the All projects tab. Both use the existing question, step, pull request, and Go counters in `crates/docket-window/src/view/picker.rs`. Unread mail does not count. When the second change lands, extract the shared sum for the tab and badge if both copies remain.

Commits: `80882823`, `631ae897`, `5a96e3cb`, `65ad323e`. The passing HEAD is `65ad323eec8da772abff73b326bf60625e409b7e`. The cached integration tip was still `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` and is an ancestor of HEAD.

## Evidence

RED runs used `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec --` followed by:

- `cargo test -p docket-platform --features window --locked dock_badge_clears_at_zero_and_caps_at_99_plus` failed with `None` instead of `Some("1")` when the label stub always cleared the badge.
- `cargo test -p docket-window --locked dock_badge_follows_decisions_across_projects_without_rendering` failed when the observer stub always reported zero. On the final fixture, a selected-project-only mutation yielded `[1, 2, 1]` instead of `[2, 3, 4, 3, 2]`. Each fixture project starts with one Go decision.

GREEN: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-platform -p docket-window --features docket-platform/window --locked dock_badge` passed both tests. The headless window test opens no window and verifies the count as questions arrive and are answered in two projects. It also checks that a repeat notification does not emit the same count.

`docket check` returned `valid: true` with existing repo warnings. The platform boundary test passed after the OS selection moved into `docket-platform`.

A full `cargo check -p docket-window --target aarch64-apple-darwin --locked --offline` stopped at `gpui_platform_apple` because Linux could not produce `shaders.metallib`. An isolated Apple Silicon `cargo check` did pass for the unchanged badge module with the same objc2 dependency versions and features. To repeat it in this worktree:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=target /usr/sbin/mise exec -- cargo check --manifest-path target/dock-badge-appkit-check/Cargo.toml --target aarch64-apple-darwin --offline
```

## Final gate

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-el0 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-el0 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```

Both commands exited 0 with `check_gate docket-el0: ok` and `gates feat/docket-el0-dock-badge: ok`. The second command reused the passing `builds/docket-el0/gates.json` receipt at the same HEAD. The full gate covers format, Clippy, workspace tests, dependency checks, lint floor, text guard, and Python and macOS script tests.

## Review notes

- Standards: Fixed the gate findings before rerunning. The test uses a channel rather than `Rc<RefCell<_>>` and creates fresh fixture files with `File::create_new`. The native availability check stays in `docket-platform`; no guard changes. No open code findings.
- Spec: The badge uses the same all-projects count as PR #451 and leaves the in-window count alone. Background model updates and label formatting have executable coverage. Native visuals and OS behavior remain unverified.
- Risk: The observer runs on GPUI entity notifications even if a window never paints. The headless test proves this at level 4. Linux has no native setter; the platform boundary test passes. No persistence, wire format, or new dependency changes. The remaining risk is that Command-Tab does not mirror the Dock badge on work_mac. Check it before considering any other mechanism.

## Try it

On work_mac only. This is a native window change. There is no browser preview unit, owner, URL, seed database, walkthrough, or recording. No Linux screenshot can show the badge.

1. In an isolated checkout at the proposed head, run `scripts/mac/check.sh --full`. Launch that build of Docket and use test projects with no pending decisions. The Dock icon starts without a badge.
2. Switch to another app without quitting Docket. File one test question without bringing Docket forward. Check that the Dock icon changes to `1` and check the Docket icon in Command-Tab without selecting it.
3. Add two more pending decisions across the test projects. Check that both places show `3`, then compare with the window's All projects total. If the Needs you tab from PR #451 is present, use its number.
4. Answer the decisions. Switch away again and check that the badge disappears at zero in the Dock and Command-Tab. If Command-Tab differs, report the Dock and switcher results separately. Do not add a second mechanism before review.

No child agents or scratch windows were started. Command terminals `t43z`, `t442`, `t446`, `t44d`, `t44k`, `t44p`, `t44z`, and `t451` have exited.
