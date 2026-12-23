## Summary

A docket release that changes what its consumers read can no longer go live on a machine whose launcher or guard hook doesn't understand it yet.

```diff
 docket contract --json            # new: consumer contract v1
+  pickups, guard paths keys, launcher fields
 scripts/install.py (Linux, paired Mac)
+  compare each consumer's declared version
+  behind -> refuse, naming the consumer (--accept-behind <consumer> to go ahead with a warning)
 scheduled updater
+  check before compiling and again before activating
+  behind -> keep the running build, name the consumer
```

Consumers declare their version in `~/.config/docket/consumer-contract/<consumer>.json`, for example `launcher.json` with `{"version":1}`. Drift tests fail when a pickup value or a guard paths key changes without a contract version bump.

Tickets: docket-nwi.35

## Evidence

- **Before:** on 2026-12-21, the Mac's docket reported pickup `granted` while its launcher accepted only `unclaimed`, so 8 grants expired. The same morning the shell guard there refused every docket command over new settings keys.
- **After:** the installer and updater tests refuse a behind consumer and name it. Contract, slots and updater suites pass: 3 contract tests, 59 slots tests and 42 updater scenarios. `test_consumer_install.py` passes 5 tests and the Mac script tests pass 36, with one platform skip. The new tests failed first.
- The full gate passed on the merge with main, `41b6003f` (`builds/docket-nwi.35/report-r2.md`). There is no Try it: the effect shows only when a consumer falls behind, which the tests cover.

This changes protected files under `scripts/` (install and Mac scheduler scripts, listed in `builds/docket-nwi.35/report.md`). Approving this pull request approves those changes.

## Merge Danger

**Door:** two-way

Rollout order after merge:
1. The skills and dotfiles coordinators ship consumer declarations: the launcher writes `launcher.json` and the guard hook writes `guard-hook.json`.
2. Docket's install receipt waits until both declarations are installed and the Mac schedulers are updated. Until then an install refuses with the consumer's name, or goes ahead with `--accept-behind`.

**Blast Radius:** installs

Every docket install and scheduled update on every machine checks consumers from now on. A missing declaration shows as "behind" by name, not as a silent failure.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
