# docket-lqi.5 — focus after Return

**Cause unproven.** The owner saw `front=docket visible=1` once. That says which process the probe reported, not whether Docket took focus back. No product change. Commit `1ef4ac42f8bb77c581bfc41e75d22e27d1a9ecf7` on `fix/docket-lqi.5-focus-return` changes only the check and its tests. Clean worktree. No push, child terminals, Mac access or window capture.

## Evidence

- Late startup activation is possible in principle: `crates/docket-window/src/lib.rs:536-547` calls `cx.activate(true)` once after the window opens. GPUI 0.3.0 orders the focused window front during construction and maps app activation to AppKit. Neither the single observation nor the source establishes when activation took effect relative to the click.
- No activation path found from send, state, refresh or reconnect. `crates/docket-cli/src/ui.rs:86-122` sends socket requests rather than launching. `crates/docket-window/src/control.rs:715,786-796` maps Graph to ShowGraph and returns state. GPUI widget focus is distinct from `activate_window`. The explicit reuse path (`ui.rs:225-229`, `crates/docket-platform/src/launcher.rs:120-134`) skips activation for `--machine`. Plain reuse occurs after the failed check, not before it.
- Each `observe` starts a fresh Swift process. It counts on-screen layer-zero windows and then reads `NSWorkspace.shared.frontmostApplication`. No cross-call cache in the script, but the readings aren't atomic. A transient or stale OS report remains possible.

`scripts/mac/launch.py` now samples immediately after Return and about every 100 ms plus probe time for three seconds before `--machine`. On failure it prints the initial reading and each change with elapsed time. `other → docket` shows a reported return before explicit reuse; `docket → other` suggests a late update or brief activation. Constant `docket` cannot distinguish a switch before the first sample from no observed switch. The trace cannot identify who requested activation. `other-2` denotes a second different process, not its name.

## Try it — owner only

Quit Docket. In a clean checkout containing the change, run once (installs the app and CLI three times):

```sh
scripts/mac/check-launch.sh
```

Keep both windows visible on one desktop, neither full screen. At Graph, click back into the terminal and press Return. Expect a three-second pause. When Docket comes forward, minimize it with the yellow button, wait two seconds and click its Dock icon. Send everything from `After Return:` through `RESULT:` or just `RESULT:` if no trace appears. Native verification remains outstanding.

## Review notes

In-session review against `81d862cccfc388fb61bb1e1334df4da7ceda5a4e`. No Critical or Important findings.

- Standards: no new dependency or identifying output. `git diff --check` clean. Main checkout `docket check` valid, no errors, 84 warnings.
- Spec: first reading still decides background eligibility and pins the PID for the later check. No retry to pass. Four focused tests passed, including duplicate suppression, visibility changes and distinct background processes. Mocked `main()` printed the trace on failure only and preserved `FAIL not-background front=docket visible=1`.
- Risk: three seconds added before machine selection; short changes between samples can be missed. No persistence, socket protocol, shared config or concurrency changes. Native timing is owner-only.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux. Final output excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (989 tests, 0 expectations)
Ran 10 tests in 0.275s
OK
Ran 16 tests in 0.004s
OK
```
