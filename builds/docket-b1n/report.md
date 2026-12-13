# docket-b1n — Go wake delivery

Branch `fix/docket-b1n-wake-retry`, base `82e57b6453ba78d8d690dba7492807f629500624`. Clean after commits `77d68d6` (ticket), `0656c58` (shared delivery), `aa805cb` (window, tests and README). No push or PR.

## What timed out

`hc send` already runs without `--wait`. A live foreground program reporting `working` acknowledged a send in 203 ms. The reproducible blocker was an **unfinished draft in an attached terminal**, not simply working. Herdr holds input by default for up to 60 seconds since the last key. Docket killed the client after 7 seconds. In the probe the paste never appeared, even after the draft was submitted. A direct `timeout 7 hc send --json --if working` showed the same behavior. This does not prove what happened in the two historical incidents, or that killing a client always prevents a paste. The hc manual explicitly warns that a failed send may have arrived.

## Before and after

- Created a disposable Git repo with `docket init --prefix probe` and new tickets. Started my own `hc run --bg` foreground Python stdin reader (t12s), emitting OSC 7501 `app=python3:state=working` and printing one `received` line per input. No child agent. Set the isolated config's only repo to that checkout, `coordinator = "t12s"`, notifications off. On silent workspace 15 launched `docket ui` via `hl.exec_cmd` with isolated runtime/config/state directories and absolute Wayland socket. As approved, a scratch-only PATH wrapper restored `/run/user/1000` before exec of real hc, allowed only get/ls and sends whose target was t12s, and was never committed. Removed the wrapper after testing.
- Verified PID, repo and route with `ui state`. `hc keys` alone did not simulate an attached user's draft. Used a Python PTY running `hc attach t12s`, typed `draft` without Enter, ran `ui send select ID` and `ui send go ID` against the isolated PID, kept the draft open for 12 seconds with additional `hc keys t12s x` every 250 ms, inspected warnings, then submitted via the PTY and detached. Checked `hc read` and the scratch events journal.
- Before: installed binary PID 3970124, probe-qyh, `wake_failed: hc timed out`, persistent ‘Could not send Go marks for repo. Check the coordinator.’ No paste. Working-only control probe-nrz did arrive.
- After: branch debug binary PID 4091308, probe-uxv, no warning during or after the hold, exactly one `received [docket] ready: probe-uxv`, no new wake failure. This live replay preceded the final lint/route-loss adjustments; the full gate ran after them.
- Closed both scratch windows. `hyprctl clients -j` and `/proc` showed only PID 3931564 with the real runtime, not mine. Killed and removed all my probe terminals. No real repo marks or answers.

## Policy and receipt table

Shared send deadline 75 seconds covers the default draft hold, idle acknowledgment and scheduling margin. Go notices retry preflight failures or explicit hc refusal codes 3/9/10/11 only. Answer, triage and PR notices share the deadline but do not auto-repeat: no ready queue to revalidate, and spec 22b prohibits replaying attempted answers. README documents troubleshooting.

| State | Event | Next / effect |
| --- | --- | --- |
| Waiting | Reachable | Sending / send |
| Sending | Refused, delays remain | Retrying / schedule 1, then 2, then 4 seconds |
| Retrying | Due, still eligible | Sending / send |
| Retrying | Offline | Waiting; show route warning |
| Sending | Success | Delivered / retire prior failures for this destination |
| Sending | Exhausted or invalid | Failed / show reason and action |
| Sending | Ambiguous | Uncertain / may not have reached; check draft and capacity |
| Any | Retire | Retired / never repaste |

All other Reachable events preserve state (including startup Baseline); remaining pairs explicitly refused. Timers refresh routes and live builds, consulting the current watched queue. A batch identity guards late callbacks. New claim or live build retires the receipt; leaving the queue drops it. A different destination starts a new catch-up as required by 22c.

## Verification and review against base

- Red: `busy_then_free` failed on the first immediate warning before implementation. Then all 18 window wake integration tests passed, including busy/free, route replacement during backoff, live build during backoff, withdrawal, ambiguous failure until claim, and exhausted attempts followed by a different successful wake. The table test checks all send-producing rows.
- Standards: existing `docket_fsm` table, pure step, effects outside; no lint/protected changes. Spec: one handoff for uncertain results; safe retry only for Go. Risk: an ambiguous failure can still lose a notice, especially with a custom long draft wait; automatic replay could duplicate it. A coordinator replacement receives its own catch-up; the window cannot retract an already in-flight paste. Queue eligibility relies on the existing file watcher. Did not test a full 75-second stall, real Claude turn, or live answer/PR delivery. No claim of exactly-once across processes or destinations.
- `docket check` valid; `git diff 82e57b6 --check` clean. `scripts/gate.sh` exit 0, tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
text guard ok (255 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.278s

OK
```
