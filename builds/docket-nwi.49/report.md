# docket-nwi.49 build report

## What changed

Slot-grant notices no longer carry the reading coordinator's Herdr sender label. `Wake::Granted` omits `HC_TERMINAL_ID` from the `hc send` subprocess, so the existing `[docket]` prefix identifies the sender. The notice text, route, delivery guard, grant timing, and number of sends are unchanged. Other notices retain their existing sender behavior. No changes to `slots.rs` or to grant ranking.

## Evidence

- Live Herdr 0.1.23 scratch probe: `hc send --if working t6z0` with the inherited caller produced `<hc from="t6yx docket-nwi.49-notice-sender">[docket] …</hc>`. The same send with `env -u HC_TERMINAL_ID` delivered `[docket] …` with no Herdr wrapper. Both sends passed the `working` guard. No live coordinator received test traffic.
- Red then green: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots a_grant_notice_from_another_projects_read_comes_from_docket_once`. Before the fix, the fake Herdr recorded `t43` rather than `no terminal`. On the final change, the test passed and pinned the destination, exact notice, and single delivery across both reads. The full focused slot suite also passed: 71 tests, 0 failures.
- `docket check` in the main checkout returned `valid: true`, with no errors and unrelated record warnings.

## Review findings

Reviewed against dispatch base `58aa75d77bb3a2227f2b6c9503b8d426cc1a286f`.

- Standards: The first two gate runs caught Clippy issues in the new code. The follow-up commits resolve them without suppressions: `Caller` is copyable, `Wake::caller` isolates sender selection, and the integration test decodes stderr as strict UTF-8. Workspace Clippy now passes. No open findings.
- Spec: The CLI test exercises a grant for one project during another project's `capacity` read, then confirms the recipient's own read does not send again. The diff leaves the grant decision and notice text alone. No open findings.
- Risk: Only the spawned send command loses the caller variable. It still uses the same client, recipient checks, status guard, and timeout. The live probe confirms Herdr's behavior. The CLI test confirms caller omission on grant delivery, and the diff limits omission to `Wake::Granted`. No open findings. Delivery across machines was not probed, and no tests targeted a production coordinator.

## Commits and final gate

- `4aea38630dc5b4f533d5650e3c733e18f4e9757c`: Send slot grant notices without the reader's terminal ID.
- `c8192b4c346ae6e7eb55931e6afafaef56fdb38a`: Keep grant sender selection within the Rust lint floor.
- `8a786790e7a46355ab31fc9c1c41c0101e9b4753`: Use strict UTF-8 for the grant test diagnostic.

Ran from the main checkout:

```sh
python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.49 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output on passing HEAD `8a786790e7a46355ab31fc9c1c41c0101e9b4753`:

```text
check_gate docket-nwi.49: ok
gates fix/docket-nwi.49-notice-sender: ok
```

Exit 0; receipt at `builds/docket-nwi.49/gates.json`. Earlier lint failures are in `gate-fail-1.log` and `gate-fail-2.log` beside the receipt.

No remaining build work. The branch is clean and unpublished. Scratch probes `t6yz` and `t6z0` were stopped; run terminals `t6z6`, `t6z8`, `t6zc`, `t6zr`, `t6zs`, `t6zt`, `t6zy`, and `t6zz` exited. No child agents or scratch windows were started.
