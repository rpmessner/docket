# docket-lqi.19 — partial: hosted fixture execution pending

`5b90e01c89925d3f11dc3c39cc3efdacba28f613` on `feat/docket-lqi.19-headless-fixtures`. The coordinator pushed it. Merging `origin/feat/docket-dnc.37.3-split-desk` before the gate reported already up to date. Pre-existing untracked ticket files untouched. No scratch terminals, native windows, Mac contact or browser preview.

## Changes and evidence

- GPUI 0.3.0's `MacPlatform::new(true)` requires the main thread. Capture and the three headless test callers now get text from `docket-platform`, which constructs `AppleTextSystem` directly on macOS. Coordinator-approved Cargo edits: optional macOS `gpui_platform_apple` 0.3 with `font-kit`, enabled by `window`, and one dependency edge in Cargo.lock. Already pinned; Linux's locked window tree selects `gpui_platform_linux`, not Apple.
- The synthetic Shell fixture uses no live connection, owner records or notification backend. It forces a factory error and missing renderer, checks the returned reason and checks model, selection, editor draft and scroll after both failures and both successes. The error test first failed with bare `no test device`. An unavailable renderer now fails with `offscreen renderer unavailable: <cause>`; there is no live fallback.
- With DISPLAY and WAYLAND_DISPLAY unset on Linux the fixture decoded two nonblank PNGs in a temporary directory, checked dimensions and rejected overwrites. Platform mode test passed. The opt-in `DOCKET_*_SHOTS` test helpers now use the same exclusive 0600 writer and prefix filenames with `offscreen-fixture-`. Ran `new_backlog_decisions` with a fresh output directory and verified both files were `-rw-------`.
- [Hosted run 49415053570](https://github.com/rpmessner/docket/actions/runs/49415053570) succeeded in 3m23s at this SHA. **Compile only:** both CLI builds and workspace test compilation passed, not Metal execution. The coordinator requested partial handoff while the test workflow awaits owner approval. Run `cargo test --locked -p docket-platform --features window` and `cargo test --locked -p docket-window` in that job. Expected locked stdout (observed on Linux):

```text
offscreen fixture 1x: (658, 800)
offscreen fixture 2x: (1316, 1600)
```

## Review against ea9ef12f677fba1a61ea8a9ca5c19265b242c379

- Standards: fixed test module placement and cfg lint findings. Platform selection stays in platform. No new lifecycle or lint exceptions. Diff check clean.
- Spec M15: fixed missing renderer diagnostics and private output in test helpers. Hosted Metal availability remains unverified. Native controls, sharpness and clipping require separate owner evidence; these fixtures do not establish them.
- Risk: existing capture API retained; factory injection is additive. No wire, record or shared configuration changes. The filename prefix affects opt-in test outputs, not user-supplied CLI paths. Concurrent creation uses `create_new`; the attempted replacement failed and the original PNG decoded. No open code findings. Not ready to close until hosted execution.

## Linux gate

`docket check` in main returned valid with unrelated claim warnings. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Window tests: 313 passed, 0 failed, 0 ignored. Output included missing evidence/recommendation warnings and offline notification diagnostics. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (530 tests, 0 expectations)
Ran 10 tests in 0.288s

OK
```

## Try it

In the docket checkout at this commit on `work_mac`, run `cargo test --locked -p docket-window -p docket-platform offscreen_fixture`. Expect two passing fixture tests and the two dimension lines above, with no window opening. If Metal is unavailable, expect a failed test naming the reason, not a skip.
