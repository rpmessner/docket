## Summary

Tickets: docket-2ht.2

Design: None: nothing a user sees changes.

Second piece of the local updater (docket-2ht): the policy and the staging, not yet scheduled or enrolled. A target revision builds in an isolated clone with its own Cargo root, then CLI and window switch together as one generation, or the whole previous one is restored. The updater never relaunches a running window; only Ready + the owner's click can.

```text
crates/docket-core/src/updater.rs    states, events, effects as a docket_fsm table; pure step
  docket updater table --json        legal steps (internal)
  docket updater identity --json     embedded DOCKET_SOURCE_SHA, build ID, window feature
scripts/updater.py                   executor
  stage    detached local clone + separate Cargo root/target; Mac reuses scripts/mac/install.py
  select   one relative `current` symlink swap; previous generation kept for rollback
  guard    serialized with manual cargo installs (Cargo's lock) and the Mac install lock
```

## Evidence

- **Before:** `docket_core::updater` and the executor didn't exist. **After:** all 112 state/event pairs match the spec's table; only Ready + Click requests a relaunch.
- A real optimized, locked Linux release built through the executor in a disposable HOME; the selected CLI reported its revision and build ID. Injected build and activation failures restored the previous generation.
- A default-root `cargo install` blocked on the lock while a candidate installed into its own root, as intended.
- `scripts/gate.sh` exited 0.
- Not verified: macOS. work_mac checks a paired install, signing and Finder following the app link across swap and rollback, in a disposable HOME.

## Merge Danger

**Door:** two-way

**Blast Radius:** install

Nothing calls this yet: polling (docket-2ht.3) and enrollment (docket-2ht.4) wire it in. docket-2ht.1 also stamps `DOCKET_SOURCE_SHA`; whichever merges second reconciles the two.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
