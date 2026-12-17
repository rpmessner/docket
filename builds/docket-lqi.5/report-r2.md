# docket-lqi.5 — Mac launch check, round 2

`39769f7091ed73130696e69ae063cbd3d5a403a9` on `fix/docket-lqi.5-launch-check`. Clean worktree. No push, child terminals or Mac access.

The check now explains window placement before installation and repeats the click instruction at Return. The original result cannot tell us which condition failed. The new `RESULT: FAIL` codes describe the probe sample:

- `not-background front=docket visible=1`: Docket still had focus. Click the terminal before Return.
- `not-background front=other visible=0`: another app had focus but no Docket window was on screen. Check for a different desktop, full-screen terminal or minimized window. The probe cannot distinguish the causes.
- `not-background front=other visible=3`: three Docket windows were on screen. Any count above one fails. Leave just one.
- `not-background front=none visible=1`: macOS reported no frontmost application. Click the terminal and let focus settle.
- `not-background gone`: the probe could no longer find the Docket process.

The fields combine, e.g. `front=docket visible=2`. Only `front=other visible=1` advances. The check keeps that PID for the existing focus assertions.

## Try it — owner only

Quit Docket. From a clean checkout containing this change, run the following once. It installs the app and CLI three times.

```sh
scripts/mac/check-launch.sh
```

Keep the terminal and Docket on the same desktop, neither full screen. When Graph appears, leave one Docket window visible, click back into the terminal and press Return. When Docket comes forward, click its yellow minimize button, wait two seconds and click its Dock icon. Send the complete final `RESULT:` line. This native run remains unverified.

## Evidence

Before the change, fake observations `81 1`, `82 0` and `82 3` all produced bare `not-background` for PID 81. `-1 1` advanced to the machine check. Afterward a Linux replay through `main()` with mocked OS calls returned the five diagnostics above. Only `82 1` reached the deliberately failing machine check. Both focused unit tests passed. Main checkout `docket check`: valid, no errors, unrelated ticket warnings.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux. Final output (timings omitted):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (989 tests, 0 expectations)
Ran 10 tests
OK
Ran 14 tests
OK
```

## Review notes

Compared with `8cc5b271ede83050559e3d2d737efe80f75e5e5e`, in session. No open Critical or Important findings.

- Standards: changes confined to the Python check and its tests. `git diff --check` clean. No identifying data added.
- Spec: all requested states covered, including the previously accepted no-frontmost sentinel. The probe also has a `gone` response, now covered separately. No later PASS condition changed.
- Risk: no product, storage, concurrency or probe protocol changes. No other in-repo reader of `not-background` found. `other` means a different frontmost process, not proof of terminal identity. The owner supplies that by clicking the terminal.
