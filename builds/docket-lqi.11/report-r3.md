# docket-lqi.11 — Mac CLI contracts

`0d3964d2443915636e671606318c447906d58cf8` on `feat/docket-lqi.11-mac-routing`. Only `crates/docket-cli/tests/commands.py` changed since `ae00f048`. Clean worktree, no push, no Mac access, no windows or child terminals.

## Cause and change

`read.rs::command_line_contracts` runs Python. Its five online fake hc scripts bypassed the Rust fixture installer. They returned an empty listing or nothing for `server status --json`, so the Mac preflight correctly rejected them before reading labels. The shared Python installer now answers that probe with a positive pid and verifies the response on every host. Deliberately offline or missing clients remain offline. The Python sandbox sets a scratch HOME and refuses installed clients in both Mac fallback directories. Production lookup and deadlines are unchanged.

## Evidence

I temporarily selected the Mac desktop path on Linux, after checking the fallback locations contained no real hc. With the original Python scripts, `cargo test --locked -p docket-cli --no-default-features --test read command_line_contracts` reproduced run 49978161466: 46 Python cases, 11 failures and 2 errors, including the same capacity tuple, slot accounting and hold errors (`/tmp/lqi11-r3-red.log`). Keeping that selector, the fixed `--test read` passed 2/2, including the Python suite (`/tmp/lqi11-r3-green.log`). Both runs used nice 19 and three build/test jobs. Restored the platform selector before gating. `git diff ae00f048...HEAD --check` clean; `docket check` in main valid, zero errors, six unrelated warnings.

## Review notes

- Standards: all online Python fixtures share one installer. No production changes or lint exceptions.
- Spec: kept the existing capacity, slot, hold and design expectations, including unavailable-client fallback. No open finding.
- Risk: the helper probes the absolute scratch executable, not PATH. The simulated Mac and normal Linux test runs passed. No change to persistence, wire formats or real-client selection.

## Remaining Mac verification

Rerun GitHub macOS full=true at this head. For a focused display-free Mac coordinator check from the checkout:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-cli --no-default-features --target-dir target/cli --test read
```

Expected exit 0, `tests::command_line_contracts ... ok`, `2 passed; 0 failed`. Native CI at this revision not yet verified.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux (`/tmp/docket-lqi11-r3-gate.log`). Missing evidence/recommendation warnings are CLI fixture output.

```text
test tests::command_line_contracts ... ok
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1046 tests, 0 expectations)
Ran 10 tests in 0.308s
OK
Ran 23 tests in 0.006s
OK
```
