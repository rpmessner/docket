# docket-geg — Clear the zbus advisory gate failure

Commit: `70d7d1a7df22b24be4a4ba91e22b04295341c034`. Base: `0d061683ebaf2460c65cac62e08e16584f37658c`.

## What changed

- `Cargo.lock`: updated `zbus` and its required `zbus_macros` from 6.6.0 to 6.9.0. The new release adds `zoter 0.3.0`, uses the existing `zocket` and `windows-sys 0.101.0` entries, and drops its direct `rustix` and `socket2` edges. No other package versions changed. No application code changed.
- `deny.toml`: RustSec lists no patched 5.x release, and the registry resolves `zbus@5` to 5.19.0. The exception for RUSTSEC-2026-0724 matches only the four exact direct-dependent versions on the locked zbus 5 line: `accesskit_unix@0.22.1`, `ashpd@0.13.13`, `atspi-common@0.13.0`, and `atspi-proxies@0.13.0`. Docket uses the session bus for accessibility, portals, and keyring integration. The residual risk is loss of the bus connection until restart, not code execution. Remove the exception when those dependencies move to patched zbus. Owner approved `deny.toml` in `docket-q-e76bf30922b1d6f5`.

## Evidence

Ran `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo deny --locked check` and the same command with `advisories` appended, before and after:

```text
Before (exit 1, both commands):
error[vulnerability]: A message with an unknown header field can cut a program off from D-Bus
zbus 5.19.0 — RUSTSEC-2026-0724
zbus 6.6.0 — RUSTSEC-2026-0724
advisories FAILED, bans ok, licenses ok, sources ok

After (exit 0, advisories only):
advisories ok

After (exit 0, full check):
advisories ok, bans ok, licenses ok, sources ok
```

With the patched lockfile and no exception, the advisories check failed only on zbus 5.19.0. With the original lockfile and the new exception, the check failed only on zbus 6.6.0: `ashpd 0.14.3`, `notify-rust 4.19.0`, and `oo7 0.7.3` were not explicitly allowed. Logs are in `/var/tmp/docket-geg-zbus-advisory/`; the temporary base copy was removed. `docket check` in the main checkout reported `valid: true` with no errors and unrelated ticket warnings.

## Review notes

- **Standards — Ready.** No findings. The lockfile diff is limited to zbus 6 and its required edges and dependencies. The one advisory exception records the reason and removal condition without loosening any other defaults. No application behavior to review on this axis.
- **Spec — Ready.** No findings. zbus 6 is patched; there is no patched 5.x; the remaining exception is bounded to the exact locked zbus 5 dependents. No code or UI changes.
- **Risk — Ready.** The real cargo-deny negative control (proof level 4) confirms the exception does not hide the old zbus 6 finding. Residual risk is the agreed zbus 5 session-bus denial of service; changing any allowlisted dependent version requires re-evaluating the exception. No live D-Bus or non-Linux runtime checks were performed; none were required by the brief.

## Final gate

Recorded from the main checkout, in terminal `t9bd` (exited 0; no test sessions started):

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-geg --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The sole gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Receipt: `~/dev/utils/docket/builds/docket-geg/gates.json`, passing HEAD `70d7d1a7df22b24be4a4ba91e22b04295341c034`.

```text
check_gate docket-geg: ok
gate: slot 3 of 3 after 2415s wait
gate: fmt 3s
gate: clippy 91s
gate: no-desktop 23s
gate: test 968s
gate: deny 1s
gate: lint-floor 0s
gate: guard-text 2s
gate: script-tests 31s
gate: mac-tests 1s
gate: total 3535s (including slot wait)
gates fix/docket-geg-zbus-advisory: ok
```

No remaining build work. Publication belongs to the coordinator.
