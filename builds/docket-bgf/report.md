# docket-bgf build report

## What changed

Fake `curl`, `op`, and `keyctl` in `crates/docket-cli/tests/jev.rs` and fake `gh` in `crates/docket-window/src/pulls/tests.rs` now use their existing test executable installer. `crates/docket-core/src/owner_ops/tests.rs` installs fake `gh` through a local helper. Each installer lets a child shell write the file in a private directory beside the destination, waits for the child to exit, sets mode `0700`, and renames the script into place. No script body, assertion, deadline, dependency, or production behavior changed.

The sweep found no additional racy writers in the parallel Rust tests. The other CLI shell fixtures, core's Herdr snapshot fake, and window's wake `hc` fake already use the child writer. The window `stub` also supplies wake's `herdr-app` and `docket` shims, so those are covered by the same change. The Python command harness writes its scripts serially, outside its one thread-pool block. The Rust `documents.rs` hook fixture is read as text, not executed.

## Evidence

Linux, 50 rounds per filter before any change to that filter's fixture and 50 after. `RUST_TEST_THREADS=3` throughout.

| Filter | Tests per round | Failed rounds before | Failed rounds after |
| --- | ---: | ---: | ---: |
| CLI `--no-default-features --test jev` | 16 | 0/50 | 0/50 |
| Core `--lib owner_ops::tests` | 4 | 0/50 | 0/50 |
| Window `--lib pulls::tests` | 20 | 1/50 | 0/50 |

Window round 3 failed in `pulls::tests::gh_failures_are_bounded_and_redacted`: `Could not start gh` instead of `GitHub timed out`. That sanitized error is consistent with `ETXTBSY` but does not expose the errno. The separate synchronized fork probe returned `Text file busy` after the parent closed and renamed the script while a sibling held the writer. With the child-shell writer, the same script ran while the sibling was still alive.

Round logs are in `builds/docket-bgf/evidence/{before,after}-*.log`. Each round ran:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --locked --quiet -p docket-cli --no-default-features --test jev
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --locked --quiet -p docket-core --lib owner_ops::tests
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --locked --quiet -p docket-window --lib pulls::tests
```

The broad window baseline was stopped before its first round finished and did not count. The workspace gate ran the broader suite. `docket check` returned valid, with existing unrelated warnings. `git diff --check` was clean.

## Final gate

Ran once from `~/dev/utils/docket`. The only recorded gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-bgf --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-bgf: ok
gates test/docket-bgf-fake-program-race: ok
```

Exit 0 at commit `71e0ab3f3df02ccf893670bb30fea7758eef5fa8`, recorded in `builds/docket-bgf/gates.json`. The receipt notes local tracking ref `5889f43d33f72a11ad833d470eb1ac6b0df89290`; the branch was built and reviewed against the brief's `94c57ebb51aa746cb58bdb7dbd2e10aa47f41209`. Clean worktree; nothing pushed.

## Review notes

- **Standards:** Ready, no findings. CLI and window reuse a proven installer without new dependency wiring; the core helper is local to the test module. No lint exceptions.
- **Spec:** Ready, no findings. All three fixture sites use child-only writing followed by mode and rename. Review excluded docket-platform and production code, as scoped. No retry, sleep, or ignored test added.
- **Risk:** Ready, no findings. The test runner has no writer for a sibling to inherit; private same-directory staging keeps the unfinished file off the executable path. The synchronized probe established the ordering at proof level 4. The repeated Rust tests exercise the real fixture callers and replacements. macOS was not run; the exact errno for the window baseline failure remains unverified.

No remaining in-scope work. Herdr terminals: `t735` (stopped; broad baseline abandoned), `t738`, `t739`, `t73d` (exited). No child agents or scratch windows.
