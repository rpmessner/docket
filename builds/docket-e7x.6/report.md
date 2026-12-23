## What changed

Commit `585edeb1cbd15644fb272e21fd3fc6a7d074046d` on `fix/docket-e7x.6-mac-unwind`, based on `a515236565aa4e19d0a5eee2fd3be231c02a3e42`.

`scripts/mac/check.sh` sets `CARGO_PROFILE_DEV_OPT_LEVEL=1` on Darwin only. Cargo's test profile inherits dev. The script still denies warnings, and the change keeps line tables and panic unwinding. It does not modify the Linux or release profiles. `docs/specs/macos.md` documents the opt-in for direct Mac Cargo commands: optimized code can be harder to step through, but file and line information remains available. The owner authorized the protected script edit in docket-q-d4adc48d7aa596c4.

## Evidence

The reported warning concerns runtime unwind data, not debugger symbols. On Rust 1.100.1, an `aarch64-apple-darwin` object probe emitted 3,504 bytes in `__eh_frame` at opt-level 0 with either line tables or no debug info. Opt-level 1 with line tables emitted 776 bytes. The probe compiled objects only; it did not run Apple's linker.

On the original brief base (`29730edb`), I linked the same Linux `docket-window` lib-test target twice with `cargo test -p docket-window --lib --locked --no-run`, changing only `CARGO_PROFILE_DEV_OPT_LEVEL`. `objdump -h` measured the linked `.eh_frame`:

| Cargo dev opt-level | ELF `.eh_frame` |
| --- | ---: |
| 0 (default) | 12,929,684 bytes (`0xc54a94`) |
| 1 (inherited by test) | 6,651,948 bytes (`0x65802c`) |

The section shrank 48.6%. This measures a Linux artifact; it does not predict the linked Mach-O section size. The opt-level 1 Linux window suite with `CARGO_BUILD_WARNINGS=deny` passed 1,052 tests, zero failures or ignores. A release `docket-fsm` build stayed `Fresh` on the second run after setting the dev override.

`bash -n scripts/mac/check.sh` passed. A stubbed `--full` run of the real script failed the expected Darwin profile assertion before the edit and passed after it. All eight Cargo invocations received dev opt-level 1 and `warnings=deny` on simulated Darwin; simulated Linux received no dev override, and neither received a release override. This verifies the script's environment, not the Mac toolchain. `docket check` returned valid with no errors and unrelated ticket warnings.

## Review notes

- Standards: No findings. The authorized script change leaves the lint and warning policy intact. The comment explains the external linker constraint and Cargo profile inheritance.
- Spec: No code changes outstanding. The native acceptance check is still open. Plain Cargo commands outside the Mac check script require the documented opt-in; no user-facing behavior changes.
- Risk: The script assertion and the real release cache probe verify that the setting is limited to the intended profile and host. Neither Linux test results nor the Darwin object probe prove that ld64 accepts the full binaries. The Mac checks below are required before merge.

## Final gate

From the main checkout, ran this once in Herdr terminal `t6d9` and waited for exit:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.6 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0. Output: `check_gate docket-e7x.6: ok`, then `gates fix/docket-e7x.6-mac-unwind: ok`. `builds/docket-e7x.6/gates.json` records the one command at `585edeb1cbd15644fb272e21fd3fc6a7d074046d`. Other finished command terminals: `t68w`, `t692`, `t69k`, `t6b0`. No interactive test sessions or previews were started.

## Remaining verification on work_mac

In an isolated checkout pinned to `585edeb1cbd15644fb272e21fd3fc6a7d074046d`, with the normal Mac-check isolation for HOME and RUSTUP_HOME, run from the checkout root:

```sh
git rev-parse HEAD
scripts/mac/check.sh --full
```

Require exit 0, no `__eh_frame section too large` or `linker_messages` warning, and PASS for `Compile workspace tests without opening a window` and `Window tests (offscreen; may not run without a display)`. Record the status of every step.

Repeat `scripts/mac/check.sh --full` on a pinned `docket-e8q` checkout rebuilt on top of this fix. In particular, `Build the window and read a ticket` must pass with no unwind warning; that step links the default-feature `docket-cli` debug binary with warnings denied. I did not access or run anything on the Mac.
