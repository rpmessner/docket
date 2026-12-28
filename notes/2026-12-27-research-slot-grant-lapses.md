# Why build-slot grants went unused in the first live week

The wait journal recorded **22 lapses**. The records support a launch blocker for three, work superseded for five, and a terminal reopened without a recorded start for one. The other 13 have no attributable cause. None of the 22 has a retained Herdr delivery receipt. Three later grants released when their tickets moved to Backlog; none of those three lapsed.

## What the records can prove

This is the same UTC week and wait snapshot as docket-nwi.22 and docket-nwi.63: December 20 at 16:01:42 through December 27 at 16:01:42, exclusive. The unit is one `lapsed` event, matched to its active grant, not one ticket. Each deadline is issue time plus ten minutes. The recorded lapse is the first read that logged expiry, zero to six seconds later in this cohort. No intervening `redeemed` or `started` matched these grants. Earlier history predates grant IDs and explicit redemption records; there, a lapse means the journal did not recognize a start, not that nobody opened a terminal.

A `granted` line proves the reservation, not a notice. The grant path can skip an unreachable route and does not retain the result of sending. The `seen` row is the first recorded read that lifts the **project's** pause after a lapse. Several lapses can share one `seen`. Reads while the project is not paused do not log it. Neither `seen` nor work on a different grant proves receipt of the lapsed grant's notice or even that its coordinator saw it in a capacity listing. For all 22, the notice receipt time remains unknown. The table records evidence of grant awareness or action separately where it exists.

## Each lapse

Dates and times are UTC in December 2026. “Read” is the pause-lifting `seen` time, not a notice timestamp. The last column names the evidence groups below; a timestamp there is not automatically a receipt time.

| # | Ticket | Job | Issued | Deadline | Lapsed | Read | Outcome |
| ---: | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | docket-1ph.1 | after pick | 20 17:17:50 | 20 17:27:50 | 20 17:27:55 | 20 17:48:17 | Unknown, A |
| 2 | docket-1ph.2 | new | 20 17:17:50 | 20 17:27:50 | 20 17:27:55 | 20 17:48:17 | Unknown, A |
| 3 | docket-7h9 | after pick | 20 17:17:50 | 20 17:27:50 | 20 17:27:55 | 20 17:48:17 | Unknown, A |
| 4 | docket-krs | after pick | 20 17:17:50 | 20 17:27:50 | 20 17:27:55 | 20 17:48:17 | Unknown, A |
| 5 | docket-xg4.38 | design | 20 17:17:50 | 20 17:27:50 | 20 17:27:55 | 20 17:48:17 | Unknown, A |
| 6 | docket-c9s.2 | after pick | 21 15:29:03 | 21 15:39:03 | 21 15:39:04 | 21 15:41:18 | Unknown, B |
| 7 | docket-xg4.40 | after pick | 21 15:29:03 | 21 15:39:03 | 21 15:39:04 | 21 15:41:18 | Unknown, B |
| 8 | docket-c9s.5 | fix | 21 15:33:47 | 21 15:43:47 | 21 15:43:53 | 21 15:47:52 | Unknown, B |
| 9 | docket-p9m.23 | new | 21 23:31:29 | 21 23:41:29 | 21 23:41:29 | 21 23:41:56 | Wrong job, C |
| 10 | docket-1ph.4 | resume | 22 19:15:48 | 22 19:25:48 | 22 19:25:53 | 22 19:26:41 | Reopened, no start in journal, D |
| 11 | docket-1ph.4 | resume | 22 19:28:11 | 22 19:38:11 | 22 19:38:12 | 22 19:49:27 | Resume no longer needed, D |
| 12 | docket-1ph.4 | step up | 23 07:29:24 | 23 07:39:24 | 23 07:39:26 | 23 07:40:25 | Runner credit and fallback, E |
| 13 | sk-xr6.78 | fix | 23 15:38:24 | 23 15:48:24 | 23 15:48:24 | 23 15:48:35 | Unknown, F |
| 14 | sk-xr6.78 | fix | 23 16:56:03 | 23 17:06:03 | 23 17:06:09 | 23 17:46:01 | Stale fix ask, F |
| 15 | sk-xr6.78 | fix | 23 17:46:01 | 23 17:56:01 | 23 17:56:04 | 23 18:03:14 | Stale fix ask, F |
| 16 | sk-xr6.78 | fix | 23 18:04:30 | 23 18:14:30 | 23 18:14:31 | 23 18:14:51 | Regrant of stale fix ask, F |
| 17 | docket-1ph.16 | design | 24 01:47:34 | 24 01:57:34 | 24 01:57:35 | 24 01:58:32 | Unknown, G |
| 18 | docket-xg4.49 | design | 24 01:47:34 | 24 01:57:34 | 24 01:57:35 | 24 01:58:32 | Unknown, G |
| 19 | docket-xg4.50 | design | 24 01:47:34 | 24 01:57:34 | 24 01:57:35 | 24 01:58:32 | Unknown, G |
| 20 | docket-1ph.17 | design | 24 01:48:24 | 24 01:58:24 | 24 01:58:27 | 24 01:58:32 | Unknown, G |
| 21 | docket-ys4 | step up | 24 17:08:35 | 24 17:18:35 | 24 17:18:38 | 24 17:19:07 | Round and restart refused, H |
| 22 | dot-b1r | fix | 25 18:08:35 | 25 18:18:35 | 25 18:18:39 | 25 18:22:46 | Coordinator took over the fix, I |

### Evidence by outcome

- **A, unknown (#1–5).** All five had left the queue at 17:12:44, before the grants in the table; that earlier exit cannot explain a post-grant withdrawal. The coordinator sent other fix rounds and began other builds at 17:21–17:23. The logs do not say whether that work displaced these grants, whether the notices landed, or whether the coordinator chose to defer these tickets. All five started on later grants.
- **B, unknown (#6–8).** A recovery entry on docket-1ph.4 at 15:31:53 documents a coordinator handoff while #6–7 were live and before #8 was issued. It proves a handoff was in progress, not which route a notice used or why these three did not start. A logged round refusal for docket-xg4.40 at 18:19:21 was a later fix round, not the lapsed after-pick grant.
- **C, wrong job (#9).** At 23:32:27, 58 seconds after issue, the coordinator logged `slot granted to new, not design_round`. The prepared job was a design round but its ticket lacked the `design` label when ranked. The launcher saw the grant and refused that job mismatch; a label correction and a later design grant let the round start. This proves awareness through the launcher, not delivery through Herdr.
- **D, resume (#10–11).** At 19:16:02, 14 seconds after #10 was issued, the coordinator logged reopening the stopped session with `launch.py resume`. The journal never recorded it as started on #10. Reopening proves an action, not a working turn or why Docket did not recognize a start. At 19:29:00, 49 seconds after #11 was issued, the coordinator logged that the report was accepted, the session stopped, and the second grant intentionally left unused while publish queued. The journal records `left` at 19:48:53, after #11 had already expired. The entry proves awareness and intent, not how the coordinator learned about #11.
- **E, runner credit (#12).** At 07:30:32, the coordinator logged that the attempted step-up terminal stopped on a credit-balance error before doing work. The loop at 07:40:38 says no launch command could redeem the regranted step-up while the runner was out of credit. That later message names the replacement grant, not #12. The failed terminal explains the unmet start prerequisite; the exact notice and command timing for #12 are not recorded.
- **F, stale finishing ask (#13–16).** All four were the same ticket and job, but timing matters. #13 expired before the first recorded republish and has no matched explanation. A new head was published on the same pull request at 16:50:56, before #14 and #15. A separate grant issued at 18:03:14 was redeemed at 18:04:09 and returned at 18:04:22 with the explicit reason that the conflict had been resolved by hand and no fix round would start. That reason supports a stale ask for #14–15 and directly precedes #16, regranted eight seconds later. The 18:20:00 `left` and the coordinator's 18:20:08 hold entry show how the repeated ask ended. They do not date awareness of the three lapsed grants. The 18:03:14 grant did **not** lapse and is not one of the 22.
- **G, unknown (#17–20).** The same coordinator launched other jobs at 01:48–01:50. The first logged action on these design tickets is after expiry; for #17 it is 01:58:56, shortly after the project read. The sequence makes other work plausible as a competing demand, but it does not distinguish missed notices from deliberate deferral.
- **H, incompatible relaunch (#21).** A 17:07:23 entry records a limited runner and that `restart` refused because an existing report was present. At 17:09:07 the owner chose a different runner. At 17:20:08 the coordinator recorded that both relaunch routes refused: `round` saw a `step_up` rather than `fix_round`, and `restart` still saw the existing report. The second entry comes after the lapse and a regrant; it does not prove the first grant was seen by its deadline. It does document the blocker that bracketed #21. After sk-xr6.97, the coordinator logged a round that used the model override and redeemed a fresh step-up grant.
- **I, coordinator takeover (#22).** The coordinator took over 34 seconds after issue, reviewed the new head at 18:12:48, and recorded passing gates on the hand-fixed head at 18:22:39. That sequence supports a fix done without a worker. The follow-on grant at 18:22:46 left at 18:22:54. No attempt or grant acknowledgement for #22 was recorded.

There is no evidence that any of the 22 went to Backlog while its grant was live. That is not proof that no unrecorded state changed between reads. For normal grants the slot rule checks whether the ticket can still wait before checking expiry; a recorded loss of eligibility in time is `left`, not `lapsed`.

## Three Backlog withdrawals after cutoff

Filing under an epic that already has Go can make a ticket grantable immediately. The coordinator reported moving these three to Backlog. Their ticket notes record the deferrals, and a separate post-cutoff history copy dates the slot outcomes:

| Ticket | Granted on Dec 27 | Left | Fresh grant | Redeemed |
| --- | --- | --- | --- | --- |
| docket-nwi.63 | 16:24:57 | 16:25:28 | 16:31:53 | 16:32:55 |
| docket-nwi.64 | 16:24:57 | 16:25:28 | 16:31:53 | 16:33:21 |
| docket-nwi.65 | 17:59:46 | 17:59:51 | 18:02:41 | 18:03:33 |

All three released within 31 seconds, before expiry, then took a fresh grant after Go. Count them as three withdrawals, not three lapses. They show why filing under inherited Go can issue an unwanted grant before a deferral, not that a Backlog move strands capacity for ten minutes.

## What to change, and what to measure first

1. **Record the grant handoff.** Save the grant ID with the route outcome (not routed, refused, accepted, or delivery uncertain) and timestamp. Record grants returned to a coordinator separately from `seen`, and record launcher attempts and pre-redemption refusals with the same ID. A successful paste is not proof of a human reading it. Keep ambiguous sends separate from confirmed refusals; this evidence does not justify blind retries, automatic launches, or a change to the ten-minute deadline.
2. **Withdraw finishing asks when the round is no longer wanted.** The repeated fix grants after a manual conflict resolution are the clearest avoidable series. sk-xr6.91 added the head-changing republish path. Verify that path before extending it; check the accepted-report and manual takeover paths separately. A grant should not reappear after a coordinator has confirmed there is no worker round to run. Do not classify the three prompt Backlog withdrawals as failures of that mechanism.
3. **Check the known launch paths before asking for another grant.** Match the prepared job to the ticket's design state. Verify the sk-xr6.97 fallback path handles an unusable step-up runner with an existing report. For #10, compare reopening a terminal with the actual start evidence for a resume; don't count an idle terminal as work merely to avoid a lapse.

Repeat the count with the same week boundaries and job split after instrumentation. Separate undelivered notices, notice without action, refused attempts, missing observed starts, and early releases. That is the test for a delivery or cadence change; neither is established as the dominant cause here.

## Reproduce the evidence

Use the private copy named `snapshot.jsonl` from the docket-nwi.22 / docket-nwi.63 snapshot. `sha256sum snapshot.jsonl` must give `136425aa5042690532fe6e974fc3196fddfdee44d39f0443678491cf80e34133`. Do not run a live capacity read. Save this block as `replay.py` and run `python3 replay.py` in the scratch directory. It prints one row per lapse with source line numbers for grant and lapse, and the later read timestamp. The `22` assertion is a check on this specific snapshot.

```python
from collections import Counter, defaultdict
from datetime import datetime, timedelta
import json

lo = datetime.fromisoformat('2026-12-20T16:01:42Z')
hi = lo + timedelta(days=7)
active, pauses, cases = {}, defaultdict(list), []
ends = {'started', 'lapsed', 'left', 'revoked', 'launch_failed', 'freed', 'owner_paused'}
with open('snapshot.jsonl') as history:
    for number, raw in enumerate(history, 1):
        if '"event":"collision"' in raw:
            continue
        row = json.loads(raw)
        project, ticket, job, event = (row[k] for k in ('project', 'ticket', 'job', 'event'))
        at = datetime.fromisoformat(row['at'])
        if at >= hi:
            continue
        key = project, ticket
        if event == 'seen':
            for case in pauses.pop(project, []):
                case[-1] = at
        elif event == 'granted':
            active[key] = [job, at, number, False]
        elif event == 'redeemed' and key in active:
            active[key][-1] = True
        elif event in ends:
            grant = active.pop(key, None)
            if event == 'lapsed' and lo <= at:
                assert grant and grant[0] == job and not grant[-1], (number, grant)
                deadline = grant[1] + timedelta(minutes=10)
                assert timedelta() <= at - deadline <= timedelta(seconds=6)
                case = [ticket, job, grant[1], deadline, at, grant[2], number, None]
                cases.append(case)
                pauses[project].append(case)
assert len(cases) == 22
assert sorted(Counter(case[0].split('-')[0] for case in cases).values()) == [1, 4, 17]
for number, case in enumerate(cases, 1):
    print(number, *(value.isoformat() if isinstance(value, datetime) else value for value in case))
```

For a neighboring event, search the copied journal for the exact ticket and omit collision-only rows. In the corresponding main checkout, search the ticket's `loop.md` for the times and quoted reasons above. Also search the other loop logs for the same grant window when checking a handoff or concurrent coordinator work. For the three Backlog cases, use `post-cutoff.jsonl`, a separate private copy of the wait journal containing the later rows, and check the corresponding ticket notes.

```sh
rg -nF "\"ticket\":\"$ticket\"" snapshot.jsonl | grep -v '"event":"collision"'
rg -n "$time_pattern|grant|hold|recovery|refus|Backlog" -- "$loop" "$ticket_record"
rg -n --glob loop.md "$time_pattern" -- "$build_log_root"
rg -n '"ticket":"docket-nwi\.(63|64|65)"' post-cutoff.jsonl | grep -v '"event":"collision"'
```
