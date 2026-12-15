## Summary

On macOS the window now notices file changes by itself (tickets, config, questions and steps, Go marks) instead of only on a manual refresh. Linux is unchanged. Nothing about how the window looks changes.

This branch contains the Mac-tests branch (pull request 161). **Approve 161 first**; until it merges, the diff here also shows its changes.

```text
crates/docket-platform/src/mac_watch.rs     FSEvents through the notify library, behind the existing Watch API
  states: Watching -> Dirty -> Watching, or Failed (shown as the existing window notice)
  watches parent folders too, so a replaced or recreated folder is still seen
  a dropped batch from the system forces a full reread instead of being ignored

Cargo (each approved by you)
  notify 8.2, macOS only, FSEvents only        docket-q-0183310160f70c97
  deny.toml: CC0-1.0 allowed for notify@8.2.2  docket-q-3398838086836cf3, docket-q-05afd468e14775c2
  docket-fsm used by the platform crate (workspace crate, no new download)
```

## Try it

Not possible until this reaches work_mac. Then: with the window open there, change a ticket from a terminal; the window should show it within about a second without pressing anything.

## Evidence

- **Before:** on macOS the window only reread on request.
  **After:** hosted Mac run 49444995420 at `f6074db`: Platform suite 12 passed, 0 failed.

| Measured on the hosted Mac | Result |
| --- | --- |
| Edit to reread, tickets | 50.9 ms |
| Edit to reread, config | 52.9 ms |
| Edit to reread, questions and steps | 54.8 ms |
| Edit to reread, Go marks | 51.9 ms |
| Idle for 60 s, four folders watched | 10 ms CPU, memory 7.4 to 7.7 MB |

- Replace, delete, rename, and a missing folder that appears later all pass for the four folders. 100 changes in a burst produce one reread.
- Linux gate: `scripts/gate.sh` exits 0 at this head.

**Not verified:**
- No real window was involved: the numbers measure the watcher alone, not drawing. The visible refresh is your check on work_mac; the ticket stays open for it.
- The "dropped batch" case was simulated, not forced from the system.
- The rest of the hosted Mac test job is still red for known reasons (CLI path tests, window tests off the main thread); other parked slices fix those.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

macOS builds gain one dependency and a background watcher; Linux builds are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
