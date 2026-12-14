# docket-ds5 — Round 2

`b17701e` single status message and launcher description; `d9ca9e3` bounded command wait and accurate screenshots. Clean branch, no push or install. Rebuilt `target/debug/docket` without the temporary probe.

## What to try

Open Go. The status line now renders one message, not a status plus an independent warning. Choose reads “Two agent sessions are running for orchard (t14f, t14g). Choose one in Go.” At 658 it wraps. None reads “No coordinator is running for orchard. 1 Go mark is waiting.” Offline and delivery trouble also use one message; Trouble retains the cause. In Go, the repo sentence sits above Start coordinator and the muted line below shows only the executable name. Without a launcher, the no-command sentence takes the button’s place.

Retook `cl-{none,choose,unset}-{658,1198}.png` beside this report. Also replaced Offline and added `cl-starting-*` and `cl-timeout-*` at both widths. All round-2 captures used the approved isolated probe build on silent workspace 15 with a scratch hc fixture, not actual agents. Temporary controls were removed before the gate. The first slow-command check revealed that `ui shot` omitted transient connection state; `shot.rs` now carries it through the snapshot and restores it. The final captures show the actual Starting and Failed states.

## Why no kill

`connection/start.rs:12–13` declares a 60-second command deadline and a separate 15-second appearance deadline. On command timeout the window reports “The start command did not finish” and restores Start if Herdr still verifies absence. It does not retry. A timeout cannot establish whether the command is mid-launch. A detached worker therefore continues draining output and reaps the child on exit. The old result channel is discarded. A permanently hung program retains that worker until exit; check Herdr before retrying.

Verified with a harmless scratch executable from window PID 1415372 using `Shell::start_coordinator` (`connection/start.rs:132`, same handler as `connection.rs:191`). The timeout screenshot showed the error and button while child 1418156 was still running at 76 seconds. Released the fixture normally at 76.54 seconds. It returned a late success; the before/after screenshots differed by zero pixels. Both scratch windows closed, no fixture processes left. Final client check showed only PID 1214002 on the real runtime.

## Checks

The first footer stacked two independently correct strings. Exact-copy tests now cover Choose, None, Offline and the single cause in Trouble. Go tests require the repo sentence and basename. The timeout regression uses a short deadline and checks Failed → Click → Starting. `scripts/gate.sh` exited 0, 191 window tests passed, no warnings. `docket check` valid with the existing stale closed docket-b1n Go warning. `git diff --check d6c3e12...HEAD` clean.

```
text guard ok (324 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.270s

OK
```
