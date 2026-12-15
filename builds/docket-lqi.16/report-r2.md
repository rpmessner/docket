# docket-lqi.16 — follow system appearance

`feat/docket-lqi.16-system-appearance` at `854c0105721e8de4a755e3a0789fb52af9c50023` contains integration `b6527d180fd1ad76ffb6688e7f2aba1f57caf905`. Clean worktree. Linux gate passed. The coordinator still needs to run the hosted Mac checks; the owner checks the live window.

- `a4b54cc` selected the platform source and connected GPUI appearance changes to window refresh.
- `403ad05` merged `648129a`, keeping the shared theme hierarchy, fonts and machine screen. The owner approved the inherited workflow and deny changes in `docket-q-4fb1804047b55be8`. Neither file differs from integration.
- `0468097` preserved Add machine input backgrounds and made headless pixel assertions use the window palette rather than the raw model.
- `854c010` merged `b6527d1`, including Mac paths, dates, Command keys, Graph gestures, native chrome and fonts.

## Standards

Reviewed the original `ea9ef12f677fba1a61ea8a9ca5c19265b242c379...a4b54cc` change and isolated this ticket after both merges with `b6527d1...854c010` (13 files). `docket-platform/src/desktop.rs` owns OS selection, GPUI event translation and observation. GPUI owns current state. The view does not poll, duplicate transitions or branch on the OS. `docs/platform.md` documents the policy. No protected file delta or open standards findings.

## Spec

M13 appearance: macOS supplies no Omarchy path for the model to read or watch. Light and vibrant light select the light palette; dark and vibrant dark select the existing dark fallback. The shell resolves before drawing either local or remote views, even without a model. Shared widgets, Decisions, Work approvals, pull cards, Graph, prose and selection consume the frame palette. The picker and shortcuts resolve model colors on render. Both tooltip entities (Tip and PullTitle) and all editor variants resolve again when rendering.

Fixed two findings. Raw light orange failed contrast (`d84e2b` on `eff1f5`); `theme.rs` now applies the existing `with_hierarchy` calculation unchanged. Replacing a cached editor palette lost the Add machine well (`editor.rs`, `machines/add.rs`); the editor now applies its background role after resolution. Both regression tests failed before the fixes and passed afterward. No open code findings. Font and title-bar design belong to lqi.15.

## Risk

The public `theme_source()` signature is unchanged. Linux file mode ignores all four appearances and retains parsed colors; system mode returns no file. Focused tests prove both policies. GPUI 0.3.0 `Window::appearance_changed` updates its cached appearance before notifying observers. The callback refreshes without reloading the model. Only immutable palette values are cached, not the selected appearance. No persistence, wire or shared configuration changes. No open risk findings beyond native verification.

## Verification

- After the second merge, `cargo test --locked -p docket-platform -p docket-window --lib -- appearance input_tests::colours mergeable_pull_uses_the_ready_colour` passed 3 platform and 8 window tests on Linux. Includes headless Decisions and pull card checks, not a native Mac screen.
- `git merge-base --is-ancestor origin/feat/docket-dnc.37.3-split-desk HEAD` and `git diff --check` against that base passed. Main checkout `docket check`: valid, no errors, unrelated claim warnings for 4bo.13 and lqi.9.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. CLI tests printed missing evidence/recommendation warnings. Final output excerpt:

```text
test result: ok. 432 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 42.38s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (782 tests, 0 expectations)
Ran 10 tests in 0.239s
OK
```

## Not verified

No hosted Mac build or test execution at this head. Linux cannot establish native callback delivery, immediate repaint without focus, or on-screen contrast and clipping at 658 and 1198 logical pixels. No Mac contact, interactive windows, scratch terminals, push or PR. Browser preview, database, walkthrough and recording do not apply.

## Try it

Owner only, on `work_mac`: with System Settings → Appearance set to Light, run this block from the docket checkout at `854c010`, then leave Local → List open with `docket-lqi` in search and switch Dark → Light in Settings. Expect a pale launch, deep blue-gray in Dark and pale again immediately, without clicking Docket or losing the query. Compare the search field, selected text, Decisions and Graph at 658 and 1198 points; report any stale or unreadable colors.

```sh
(
  set -eu
  trial=$(mktemp -d /tmp/docket-appearance.XXXXXXXX)
  export XDG_RUNTIME_DIR="$trial" XDG_CONFIG_HOME="$trial/config"
  export XDG_STATE_HOME="$trial/state" XDG_DATA_HOME="$trial/data"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
  cargo run --locked -p docket-cli -- ui
)
```
