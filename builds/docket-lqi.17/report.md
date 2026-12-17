## Summary

Existing alert rules → background worker → Docket.app permission → Notification Center completion. GPUI supplies foreground presentation. The platform checks `org.docketapp.Docket` before touching the center. Bare executables keep the unavailable message. Denial adds one window notice and stops sends for that window, not badge updates or coordinator wakes. No Herdr dependency.

Tickets: docket-lqi.17

Commits: `963e1f2c`, `bb88ed78245f873f4cb40cb25d4e2b498404ebc1` on `feat/docket-lqi.17-mac-alerts`. No push. Finished command terminals: `t2d7`, `t2d8`; no agent sessions or open windows.

## Evidence

- **Before:** two questions after denial made two attempts (test failed: left 2, right 1); only stderr reported failure. **After:** one attempt and one window notice. Four headless desktop alert tests passed with `PATH=/usr/bin:/bin` (no hc), including startup, repeats, active list, disabled, question and pull. Three fake-center tests passed, including concurrent authorization and a send held pending until native completion.
- Final `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (1032 tests, 0 expectations)`; Python 10 + 23 OK. Main checkout `docket check`: valid, no errors, unrelated claimed-ticket warnings.
- A throwaway `target/mac-probe` crate type-checked the actual notification modules and tests with `CARGO_BUILD_WARNINGS=deny` for `aarch64-apple-darwin` against the native bindings. Not a Mac app build or a delivery observation. No browser preview: native window only.

**Mac coordinator — display-free, from the reviewed checkout on work_mac:**

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-platform --features window --lib notification::
# 4 passed, including unbundled_test_binary_refuses_before_requesting_permission; no permission prompt.
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-window --lib desktop_alerts
# 4 passed; simulated offline stderr is expected.
nice -n 19 env CARGO_BUILD_JOBS=3 scripts/mac/install.sh
# Checkout SHA, ~/.cargo/bin/docket, ~/Applications/Docket.app (absolute paths).
/usr/bin/plutil -extract CFBundleIdentifier raw -o - "$HOME/Applications/Docket.app/Contents/Info.plist"
# org.docketapp.Docket
```

Use the installed app, not the bare CLI, for live evidence. Prepare the demo with notifications enabled and a waiting question or pull before the next owner launch. `scripts/mac/check-launch.sh` uses a disabled fixture, so it cannot prove delivery. **One owner step:** when macOS asks whether Docket may send notifications, choose Allow and report whether Notification Center shows one Docket summary for the demo. macOS normally asks on the first eligible send only if permission is undecided; prior grants/denials do not prompt again.

## Merge Danger

**Door:** Two-way. Revert both commits; macOS retains its own permission choice.

**Blast Radius:** Desktop. No record, wire or config changes. The synchronous platform API remains available. The decision is cached for the app lifetime; relaunch after changing permission or an authorization service error.

## Review notes

Against `77056ae8f48a9d3f01ead852116f563c9a156277`, in session:

- Standards: replaced an ad hoc denial flag with explicit permission transitions and a table test. Native calls stay in docket-platform; no unsafe code or lint exemptions.
- Spec: added the Mac-only bare-executable refusal test. Existing Linux text and suppression rules retained. Host checks complete. Actual installed Allow/Deny, startup and fresh question/pull entries, repeated refresh and disabled behavior on Mac remain unverified. No Mac window opened, driven or captured.
- Risk: two pending sends share one permission result. The fake center proved neither send completes before permission and a failed post is not counted as success. In-flight denials cannot warn twice. No open Critical/Important code findings. Native acceptance does not prove an entry was visible; the live M14 check remains with the coordinator.
