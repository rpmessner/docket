# docket-m5x — round 2

Merged integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` into `feat/docket-m5x-drop-foreman`. New, tested HEAD: `1ab2afb4e10dcda3c22c441590a88806112be54d`. The worktree is clean. Nothing pushed.

## Conflict resolution

`crates/docket-platform/src/lib.rs` was the only conflict. Kept #433’s `foreman_registry_source_dir`, which is called only by the explicit `docket registry adopt` command. Dropped `legacy_registry_dir` as intended by #431. Normal registry lookup never reads Foreman’s registry or prints a fallback notice. The old checkout lock and actor fallbacks remain removed; Docket’s own registry, lock and actor behavior are intact.

## Verification

Focused command (56 tests passed, exit 0):

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-platform -p docket-cli --no-default-features --test directories --test boundary --test registry --test documents --test write --test foreign
```

This covered all four adoption cases, normal registry routing and the missing-registry diagnostic when only Foreman’s registry exists, `FOREMAN_ACTOR` being ignored, and Docket-only checkout locking, contention and release. `docket check --json` in the main checkout returned `valid: true` with no errors and unrelated ticket and work-branch warnings.

Exact final gate command list (one command):

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-m5x --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-m5x: ok
gates feat/docket-m5x-drop-foreman: ok
```

Exit 0 is recorded for `1ab2afb4e10dcda3c22c441590a88806112be54d` in `builds/docket-m5x/gates.json`. The command terminals `t45q` and `t45s` both exited. No child agents or scratch windows were started.

## Review

- **Standards:** No findings in this round’s resolution. OS path and environment lookup stay in `docket-platform`; the pinned boundary test is unchanged and passed. `git diff --check 9d4c274f...HEAD` passed. Against the brief’s older base (`793ad202`), the check reported two inherited blank lines at EOF in `builds/docket-6wr/brief-r3.md` and `builds/docket-nwi.14/brief-r3.md`; left those other tickets’ documents alone.
- **Spec:** No open findings. Inspected the round’s only resolution with `git show --remerge-diff`; the #433 adoption code and tests are unchanged from integration, and all three #431 fallback regressions passed. Unrelated integration changes were not re-reviewed.
- **Risk:** The focused CLI and repository tests show that explicit adoption still copies and routes through Docket’s own files, and that Docket writers still respect their checkout lock. A Foreman-only machine loses automatic registry routing, and Foreman writers no longer coordinate with Docket via the old lock. The `work_mac` registry check is a coordinator pre-merge check, not verified by this build.

### Foreman references left on purpose

- #433’s explicit adoption command, help, fixtures and tests, and its platform source locator. These do not participate in normal lookup.
- Existing hook path and migration warning (`.foreman/hooks`, core `check.rs`, CLI tests and README setup), historical stage-record field and fixtures, and status/help-test comparisons with historical behavior. These are outside the three fallbacks.
- Opt-in parity and corpus tools, the pinned platform boundary test, and tests that supply the retired inputs to prove they are ignored. Ticket and document history was not edited.
