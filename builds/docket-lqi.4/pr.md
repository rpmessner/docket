## Summary

Tickets: docket-lqi.4

The two macOS owner checks become commands you type on the Mac. Both were filed as steps that said to paste a long block from a report on another machine; you answered "there's no way for me to copy from this machine and paste into the mac". Nothing can be pasted there and no file can come back, so each script judges its own result and ends with a short line you can read out.

```diff
 scripts/
+  mac/check-control.sh    # two isolated windows A and B; a command sent to one must change only that one (docket-lqi.4)
+  mac/trace-swipes.sh     # prompts one two-finger swipe at a time and reads the gesture trace (docket-lqi.14)
+  mac/run.py              # builds, opens the windows in a temporary folder, prompts, cleans up
+  mac/checks.py           # the judging: states and trace lines in, verdict out
+  mac/test_checks.py      # judging tests with recorded samples; run on Linux
 gate.sh
+  python3 -B -m unittest discover -s scripts/mac
```

No product code changes. The scripts use only a temporary folder for config, state and a local clone; they never read your real config, records or windows, and they close their own windows and delete the folder on exit. They change no system setting: the swipe check asks you to switch "Swipe between pages" yourself and reminds you to restore it.

You approved the gate line in question docket-q-ca82b57c709b9b08.

## Try it

On the Mac, after pulling this branch's merge, from the checkout root:

1. `scripts/mac/check-control.sh` — press Return when both windows have loaded; do not click them. It ends with `A ok`, `B ok`, `RESULT: PASS`, or `RESULT: FAIL` and a short code such as `A-peer`.
2. `scripts/mac/trace-swipes.sh` — follow the numbered prompts (swipe, then press Return). It ends with one line per attempt (`back1 ok` … `cancel ok`) and `RESULT: PASS`, or `RESULT: FAIL back3-none`.

Tell me the last lines of each.

## Evidence


Captured: 34672225a513a1627368135e02a238eb3e3cafe9 915c7efe3be983cac3eed5cdbbd1c6c2a4341a21

No pictures: scripts only.

- **Before:** both checks existed only as blocks to paste; both steps came back as not doable.
- **After:** `python3 -B -m unittest discover -s scripts/mac`: 3 tests passed. Cases: wrong window answers, the other window moving, no change in the target, empty or mixed events; swipe direction, duplicates, skipped steps, ends of history, no gesture delivered, scroll only, cancelled swipe, setting off, Graph.
- On Linux both commands build, then stop with `The window check requires macOS.` and `RESULT: FAIL macOS`.
- The driver was run against stand-in programs: each window got its own temporary home, both prompt flows completed, and every started process was gone afterwards.
- `shellcheck` passed on both wrappers. `scripts/gate.sh` exited 0.

**Not verified:** neither script has run on a Mac. Real window behaviour, the trace format as macOS delivers it, and Python 3.9 on the Mac's default path are untested; the first run there is the test.

## Merge Danger

**Door:** two-way

**Blast Radius:** scripts

One new gate line that runs three fast tests. If a script misbehaves on the Mac it affects only its own temporary folder and windows.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
