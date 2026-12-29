## Summary

Tickets: docket-bgf
Design: None: nothing a user sees changes.

The last test helpers that wrote a fake program and then ran it now use docket-1xt's safe ordering, so a parallel test can't hit "Text file busy".

```diff
 fake programs written by tests
-  docket-cli tests/jev.rs: curl, op, keyctl            written by the test process, then run
-  docket-window pulls/tests.rs: gh (also wake's herdr-app, docket)
-  docket-core owner_ops/tests.rs: gh
+  all: a child shell writes the file in a private directory next to its destination
+       and exits; then mode 0700, rename into place, run
```

docket-cli and docket-window use their existing test installer. docket-core has a small helper local to its test module. No script body, assertion, deadline, dependency or production code changed. A sweep found no other racy writers in the Rust tests.

## Evidence

50 rounds per filter at `RUST_TEST_THREADS=3`, before and after:

| Filter | Failed before | Failed after |
| --- | ---: | ---: |
| docket-cli `--test jev` | 0/50 | 0/50 |
| docket-core `owner_ops::tests` | 0/50 | 0/50 |
| docket-window `pulls::tests` | 1/50 | 0/50 |

- **The failure before:** `gh_failures_are_bounded_and_redacted` reported `Could not start gh` instead of `GitHub timed out`. That's consistent with ETXTBSY, but the sanitized error hides the errno.
- **The mechanism:** a fork probe shows a sibling holding the write handle gives `Text file busy`, and a child-shell writer doesn't.
- **Gate:** `scripts/gate.sh` passes at 71e0ab3f.
- **Not run:** macOS.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Test helpers only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
