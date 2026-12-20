## Summary

Tickets: docket-e7x.2, docket-e7x.1
Design: None: nothing a user sees changes.

A Mac enrolled through the supported path can now check in with this desktop. On work_mac the updater rejected every poll because enrollment never recorded which desktop it belongs to or the Mac's alias, the LaunchAgent couldn't find `hc` under launchd's default PATH, and the scheduled job had no source to verify receipts against.

```diff
 scripts/bootstrap --enroll
+  --desktop NAME: looks it up in `hc machine ls`, shows name and ID; never guesses
+  --alias (or a prompt): the Mac's name on the desktop
+  shows desktop, alias and canonical source before asking for consent
+  records the absolute hc path; prepares a private bare mirror of the canonical repo
 LaunchAgent / systemd unit
+  --hc ABSOLUTE --source MIRROR --fetch-remote ...   (works with launchd's default PATH)
 poller status
-  missing desktop -> rejected; missing alias -> current, no check-in; missing hc/source -> offline
+  each missing piece is named; a real receipt rejection writes its reason as last_error
```

Receipt checks, the refs they trust (`main`, `integration`), identity and replay checks, and the check-in format are unchanged.

## Evidence

- **Before:** bootstrap didn't know `--alias`, and no mirror existed. The unit had no `--hc` or source arguments. The poller misreported each missing piece, and an off-history receipt left no reason.
- **After:** 47 enrollment and updater tests and 29 Mac script tests pass. End to end, the generated LaunchAgent command ran under `/usr/bin:/bin:/usr/sbin:/sbin`, fetched from a fixture upstream, read a fake Herdr receipt and checked in to a real docket CLI with a scratch registry. The registry then listed `fixture-mac` as current, and removing the alias made that test fail with `missing machine alias`. An off-history receipt is still rejected, now with its reason recorded.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 9c3b935e on base 40833877.
- **Mac (work_mac, scratch home, made-up data, f05d643a):** the new 'Updater enrollment and scheduled check-in' step of `check.sh --full` passes, and so do the 47 enrollment and updater tests (3 Linux-only skips). The other 11 failures are the known Mac test failures that #474 fixes; this branch doesn't contain it. The live updater, enrollment and LaunchAgent were unchanged.
- **Not verified:** a fresh unattended Mac build, real launchd and Herdr routing, and the live footer. Those come in the owner's re-enrollment on work_mac, after #416 and #477 merge and the desktop publishes a fresh receipt.

## Merge Danger

**Door:** two-way

**Blast Radius:** mac-updater

New enrollments record more fields, and older bootstrap scripts reject them, so re-enroll only with this version.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
