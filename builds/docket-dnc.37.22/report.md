# docket-dnc.37.22 — Coordinator recovery

Branch `feat/docket-dnc.37.22-coordinator-ended`, clean against base `2746532cf1abb56f68b0ad63b903c278dfdcae05`. Commits: `7472a09` supplied ticket and note first, `e2ba85f` implementation and tests, `ea7a989` README and spec decision 36. Hooks passed. No push, PR or ticket close.

## Behavior and table

The state-machine-skeleton principle kept both recovery paths in `crates/docket-core/src/coordinator/link.rs`. All states accept Hangup → Ended or HangupGlobal → EndedGlobal. Both allow Resume → Starting [Launch] and Fresh → Starting [LaunchFresh]. Only EndedGlobal also allows Focus → Focusing [FocusTerminal]. None and Global keep Start; busy states refuse further actions. Found, Fallback, Candidates, Empty and both hang-up observations emit ClearFocusError. Offline doesn't clear it. A new action clears the previous message. Even a poll with unchanged routes clears a stale focus failure. Tests iterate TABLE.

Isolated `HC_SESSION=dnc3722`, SHELL=/bin/sh, scratch config/data/state, unchanged XDG_RUNTIME_DIR: `hc ls --all --label role=coordinator --json` supplied addresses and state, not finish times. `hc get t3` after hanging up my trapped shell returned `state=finished`, `labels.role=coordinator`, launch `cwd`, `exit_code=129`, `reason=killed`, `finished_ms=1797222766814`. A raw signal without a trap gave null exit_code. Docket selects the newest finish at the main checkout *before* testing exit 129/143. A newer normal exit suppresses older hang-ups. History is separate from live routing and counts; live is read last. The existing notification backend sends `<repo>: coordinator ended` once per address per window, honoring notifications=false. No notices for offline or replaced sessions.

Start/Resume run `--focus REPO`; fresh runs `--focus --fresh REPO`; fallback focus still uses `--focus --expect ADDRESS REPO`. No shell. The child PATH starts with current_exe's directory and retains every inherited entry. Start/Resume accept the existing started/already-running confirmation or exactly `REPO: last coordinator OLD ended by hang-up at TIME` then `REPO: resumed OLD at NEW`. Both prefixes and OLD must agree. Herdr must confirm NEW. Fresh requires a single line. An unsupported --fresh reports `this launcher cannot start fresh: update coordinator-start`. No resume logic in Docket.

## Evidence

Before changes the rendered regression failed with `Coordinator: lead (global)` instead of Resume. Additional scope reproduced both the inherited shim winning `command -v docket` and the focus error lingering on reload. Now `ended_coordinator`, `coordinator_controls`, `coordinator_failures`, `session_between_render_and_click`, the reply parser and table tests all pass. The private test binary is named docket and runs from a directory with a space ahead of a deliberately failing shim. The recording launcher verifies the exact child PATH, executable lookup and argv.

GPUI rendered clicks and 2× captures, no desktop window opened. `hyprctl clients` found no scratch docket PID. Files:

- `/tmp/dnc3722/final/watch-ended-658.png`
- `/tmp/dnc3722/final/watch-ended-1198.png`
- `/tmp/dnc3722/final/watch-ended-global-658.png`
- `/tmp/dnc3722/final/watch-ended-global-1198.png`
- `/tmp/dnc3722/verified.png` — four footer crops at logical size.

UX affordance: initial minor issue, the global button wrapped at 658. Reduced horizontal padding from 12 to 8 px on these controls. All three now align on one row before Builds at both widths (bounds asserted). Neutral status text, one blue Resume button, two quieter secondary buttons. Clickability, state visibility, primary action and discoverability pass. No overflow menu needed.

`SHELL=/bin/sh scripts/gate.sh` exited 0; `/tmp/dnc3722/gate7.log`, including 240 window tests passed. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (397 tests, 0 expectations)
Ran 10 tests in 0.260s
OK
```

`git diff --check 2746532...HEAD` clean. `docket check` valid, sk-s2q closed, existing stale Go mark warning for docket-b1n.

## Standards

No blocking findings. One exhaustive machine, no new dependencies, protected files, lint exceptions or Go/backlog module changes.

## Spec

No missing acceptance items found. Normal exits, both hang-up codes, different checkout, offline, live replacement, two distinct address notices, deduplication, fresh refusal/retry, fallback focus, resume confirmation and the two added regressions exercised.

## Risk

Level 4 evidence: `test input_tests::wake::ended_coordinator ... ok`, `test input_tests::wake::coordinator_controls ... ok`, `test input_tests::wake::session_between_render_and_click ... ok`. Only authorized clicks run the recording executable after a fresh check. Finished terminals never become delivery targets. History has a separate 250 ms budget (`herdr.rs:130`); if the scan fails or times out, live routes remain usable but ended information is unavailable that poll. Not load-tested with a large retained history. Real launcher, real coordinator, owner's desktop and OS notification delivery deliberately not exercised; the notification seam was recorded.

## Try it

From this checkout, run `SHELL=/bin/sh cargo test -p docket-window --locked coordinator` for the isolated click suite, or open `/tmp/dnc3722/verified.png`. Expect Coordinator ended plus age, Resume coordinator, Start a new one and, when present, lead (global). The test clicks Resume and checks that the status changes to Coordinator: t42, not the old t38.
