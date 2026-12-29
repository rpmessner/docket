## Summary

Tickets: docket-e7x.4 docket-e7x.7
Design: None: nothing a user sees changes.

The Mac's scheduled updater can build docket by itself, and it never replaces what is installed with an older docket. Bundled as one pull request at the owner's request.

```diff
 enroll (scripts/bootstrap, enrollment.py)
+  record cargo's absolute path in the private grant   # launchd's PATH has no cargo
+  refuse an alias equal to the pinned desktop's name (also in --check)
 scheduled run (updater.py, updater_schedule.py, managed.py)
+  run cargo from the recorded path; LaunchAgent PATH unchanged
+  failed build -> command, exit and stderr to schedule.err.log (secrets redacted); check-in still failed/build
+  first managed Mac generation: target must be the installed DocketCommit or descend from it
+    older or unrelated -> refuse, naming both commits; unreadable history -> refuse
+  CLI no longer matches enrollment but the signed app and CLI match -> local status "hand install"
+    one recovery line per enrollment; no failed check-in; never runs the changed CLI
 Linux migration, managed-to-managed generation policy, check-in wire format: unchanged
```

**Terminal text:**
- Alias prompt: `Name for this machine (not the pinned desktop):`
- Alias refusal: `The alias names this machine, not the pinned desktop. Choose a different alias.`
- Missing cargo at enroll: `Cannot enroll: cargo not found on PATH. Install Rust or fix PATH and retry.`
- Older grant: `This enrollment predates the recorded Cargo path. Run scripts/bootstrap --revoke and enroll again.`
- Hand install: `Found a hand install at <revision>. Run scripts/bootstrap --revoke and enroll again to hand it back to the updater.`

**Protected files**, all under `scripts/`: `bootstrap`, `enrollment.py`, `mac/check.sh`, `mac/install.py`, `mac/test_check.py`, `managed.py`, `test_enrollment.py`, `updater.py`, `updater_checks.py` and `updater_schedule.py`.

## Evidence

- **Mac, at 8b093680** (the Mac checks session; isolated checkout, scratch HOME and RUSTUP_HOME; the live LaunchAgent, plist, enrollment and installed CLI unchanged):
  - check.sh's own `check_updater` passed: `test_enrollment.py` 10 OK, and `updater_checks.py` passed all 10 named tests. They cover:
    - the launch agent reaching Cargo under `/usr/bin:/bin:/usr/sbin:/sbin`;
    - safe failed-build diagnostics;
    - legacy enrollment recovery and missing prerequisites;
    - an unverified SHA rejected;
    - an ancestor refused even after the installed CLI was reviewed, and a descendant accepted;
    - unavailable history refused;
    - a hand install reported once, without being run or replaced.
  - `build_cli` passed. `env PATH=/usr/bin:/bin:/usr/sbin:/sbin cargo --version` printed `cargo 1.100.1`.
  - Full `check.sh` stopped at "Build the window" on the `__eh_frame` linker limit. That is fixed by docket-e7x.6, merged before this pull request.
- **Before:**
  - The scratch plist poll under launchd's PATH reported `retry` / `failure_stage: build` without reaching Cargo, and the log had no command.
  - Enrollment accepted the desktop's name.
  - A scratch Mac rollout offered an ancestor of the installed revision returned `Current` (it would have replaced the newer install).
- **After:** 49 updater, 91 script and 35 Mac-script tests pass (one Swift SDK test skipped on Linux). The hand-install line appears once across separate workers, an offline poll and a prerequisite-error exit.
- **Not verified:** a real unattended build under the live LaunchAgent. That happens after the merge, when the owner re-enrolls the Mac under its own name.

## Merge Danger

**Door:** two-way

**Blast Radius:** mac-updater

The updater refuses rather than guesses: unreadable history or a hand install stops it until the owner re-enrolls. The check-in format is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
