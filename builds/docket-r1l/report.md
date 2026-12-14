# docket-r1l — Linux app launcher

Branch `feat/docket-r1l-launcher-entry`: `1a93223` launcher and single-window behavior, `bb5ebab` integration update from `9adb8ef` at coordinator request, `5e50e93` exhaustive window replies. No push. Pre-existing untracked `tickets/docket-r1l.md` left alone.

## Try it

After installing the updated default-feature binary, run `docket ui install-launcher`. Search for **Docket** in Omarchy's app menu. Choose it to open the dashboard. Close it and choose it again to reopen. With the window still open, launch again from another workspace: expect Hyprland to focus that same window. If focus isn't available, no second window opens and the command prints `A docket window is already open.`

Native desktop only. No browser preview, database, walkthrough or recording. I did not install to the owner's applications directory or change config. Coordinator/owner still needs to check real menu visibility and focus transfer.

## Evidence

- Help lists `ui install-launcher`. `desktop-file-validate` passed for `/tmp/docket-r1l/final/applications/docket.desktop`. A second install left contents, inode 14570942 and nanosecond timestamp unchanged. A scratch unrelated file survived installation refusal. Make Operations Idempotent: compare before writing and atomically replace only managed entries.
- On Hyprland 0.57.2, `gio launch` of the scratch entry twice on silent workspace 15 left exactly one scratch window (1226570), working folder `/tmp/docket-r1l/home`. Without compositor access the second command reported `A docket window is already open.` A recording hyprctl captured `dispatch` and `hl.dsp.focus({window='pid:1226570'})`; Hyprland accepted the PID lookup and dispatcher construction. Actual focus transfer was deliberately not dispatched on the live desktop, per scratch no-focus rule. Closed scratch PID after runtime verification. Final check found only the normal runtime, no scratch windows. Finished terminals: t1gk, t1gr, t1h1, t1h2.
- Main checkout `docket check`: valid, no errors; existing stale Go warnings for docket-b1n and docket-dnc.42. Both commits passed hooks.

## Standards

Reviewed against `1904e49e6443b505d673bfee2fac018b889a998f`, isolating launcher changes from coordinator-requested integration. Fixed test layout, assertions in a Result test and wildcard reply matching flagged by Clippy. No open findings. Platform calls confined to docket-platform; no protected edits. Declined: sibling changes already on integration.

## Spec

No open implementation findings. CLI, README, Linux entry and second-launch behavior covered. Both pure tests failed before implementation and pass now. Unsupported hosts get a Linux-only message. No removal command; avoiding deletion of an unrelated entry. Declined: macOS runtime and owner's live menu/focus, not safe to exercise here.

## Risk

Addressed concurrent startup with a runtime directory lock held through window lifetime. Holding the lock externally before socket creation and invoking the binary returned `A docket window is already opening.` Existing sockets use State and require matching PID; no wire change. Managed marker and regular-file check protect unrelated entries. No open critical or important findings. Limitation: Linux launches require a usable XDG_RUNTIME_DIR, as does socket discovery. Declined: other compositors' focus behavior.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 (t1h2). Full log `/tmp/docket-r1l/gate3.log`. Rust result lines total 453 passed, 0 failed, 0 ignored. Final output excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (455 tests, 0 expectations)
Ran 10 tests in 0.267s
OK
```
