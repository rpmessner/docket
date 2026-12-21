# docket-7kz build report

## What changed

`crates/docket-cli/tests/window_address.rs` now unlinks `18.sock` before dropping the retired fake listener. The test deliberately keeps a duplicate listener descriptor open across `docket ui send graph`. This models the window between a concurrent fork inheriting the descriptor and exec closing it. A dropped descriptor alone does not make the socket unreachable while another descriptor remains open. The test still checks refusal with two live listeners, explicit PID selection, and exclusion of the stale `17.sock` and symlink `20.sock`.

The CLI had not started writing the request. It saw 18 and 19 as live, reported ambiguity, and dropped both discovery connections. The fake server on 19 then read EOF on its second accept. The change is confined to the fixture. No client code, timeouts, wire framing, or reply limit changed; docket-39o is untouched.

## Evidence

- **Unchanged baseline:** Iteration 62 reproduced the prior gate failure: `missing or too long window message` in the fake server and a failed only-live assertion. With only CLI stderr added to the assertion, iteration 77 reported `multiple windows; set DOCKET_WINDOW_PID to one of [19, 18]` alongside the same server error. We observed the unexpected live socket, not the specific child that held its descriptor.
- **Deterministic red/green:** With a duplicate of the retired listener open and no unlink, the focused test failed with the same ambiguity and fake-server EOF. Adding the unlink made it pass with the duplicate still open. The full no-default-features `window_address` suite passed 5/5, including the silent peer timeout.
- **Stress:** 500/500 iterations under the same load after the unlink, then another 500/500 at final HEAD after changing the assertion to checked UTF-8. Each iteration ran the four fast `window_address` tests with three test threads and three `yes` workers sharing CPU 5. The loop skipped only the ten-second silent peer test, which ran separately and in the workspace gate.

Focused commands, run in the build worktree:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test window_address only_live_sockets_count_and_selection_is_explicit -- --nocapture
timeout 600 nice -n 19 taskset -c 5 bash /tmp/docket-7kz-stress.sh target/debug/build/docket-cli/4163414861f41151/out/window_address-4163414861f41151 500
```

## Review

- **Standards:** The first gate rejected `String::from_utf8_lossy` under the workspace lint policy. Replaced it with checked UTF-8, matching the existing ambiguity assertion. No open findings.
- **Spec:** The deterministic regression and loaded loop exercise the real CLI against the fake listener. There are no changes to what a user sees. No open findings.
- **Risk:** Unlinking the private test path keeps discovery from reaching the retired listener even when its descriptor is still open. The real CLI proved this in the red/green test. Only the fixture changed. No open findings. The stress loop ran on Linux only; no desktop check was needed.

## Final gate

Passing HEAD: `63536ad6c970f773fb5ede801fb9f0425ba121e8`. The cached integration tip was still `40833877aa09603d4933ec455ff2bb578aa23583`, already an ancestor. Commits: `584e0149` (fixture and regression), `63536ad6` (checked stderr).

Command run from the main checkout:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-7kz --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Ordered gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Receipt: `builds/docket-7kz/gates.json` (exit 0). First-attempt lint log: `builds/docket-7kz/gate-fail-1.log`.

```text
check_gate docket-7kz: ok
gates fix/docket-7kz-wire-flake: ok
```

`docket check` also reported `valid: true` with existing repository warnings. No build work remains. No PR or push. No child agents or preview. Finished command terminals for coordinator removal: `t52d`, `t52f`, `t52g`, `t52p`, `t52s`, `t52w`, `t52y`.
