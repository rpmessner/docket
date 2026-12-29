# Working turns held most of the slots in the first live week's long waits

Working turns account for **81.76% to 100% of occupied slot-seconds** in every cohort and total previously attributed to full capacity. Two cohorts also hit full capacity while the journal gave the job a different exclusion. Working turns still account for a majority there. Neither launching nor starting reservations account for any measured slot-seconds in these intervals. Older grants lack redemption records, so this does not rule out time spent launching under an older version.

## Try spreading starts before changing the total

Keep the total and rank tiers unchanged. On comparable busy days, spread batches of approvals and non-urgent finishing requests. Leave urgent finishing work and work already approved alone. Smaller batches could reduce how often many turns start together and leave an opening sooner for the next job. That redistributes the same work; it does not add capacity or shorten a working turn. If turns already occupy every slot for hours, spreading requests may move the wait earlier instead of shortening it.

Compare the same grant-cohort p90s, waits still open at cutoff, time full by configured total, and completed jobs. Also track the time from work being ready for approval or a finishing request to its grant, including any deliberate delay. That checks whether a lower slot-wait p90 represents a real improvement. Keep the separate grant-lapse investigation. These six tails do not support changing the rank tiers.

## Which waits and which holders

This uses the frozen snapshots from docket-nwi.22 and docket-nwi.63. Grants enter the cohort from 2026-12-20 16:01:42 UTC through 2026-12-27 16:01:42 UTC, exclusive. A wait can begin before the window and ends at the grant, whether or not the grant gets used. The tail includes every sample at or above its nearest-rank p90, including ties. Match these anonymized cohorts to the earlier tables by job, grant count, and p90:

| Cohort | Job | Grants | p90 in seconds | Tail grants |
| --- | --- | ---: | ---: | ---: |
| A | New | 125 | 18,457 | 13 |
| B | Design round | 68 | 30,029 | 7 |
| C | New | 212 | 4,126 | 22 |
| D | New | 50 | 3,187 | 6 |
| E | New | 20 | 2,597 | 3 |
| F | Fix round | 9 | 11,115 | 1 |

One job-second is one tail job waiting for one second. One slot-second is one holder occupying a slot for one second of that job's wait. For example, four holders with two jobs waiting for one second contribute two job-seconds and eight slot-seconds. Concurrent tail waits therefore count the same occupancy more than once. Shares divide by occupied slot-seconds, not the configured total times elapsed time. Some reads have more occupants than the total, so those denominators are not interchangeable. The table describes these waits, not overall utilization or the effect of changing the total.

- **Journal** matches the earlier study: a positive configured total, no free slot before rank, and `no_free_slot` for the job. Use the last read per second and carry it forward only to the next read and only across gaps of at most 60 seconds.
- **Also full** uses the same capacity test and coverage but the job did not have that exclusion. This is occupancy evidence, not evidence that capacity was the job's only obstacle.
- **Early estimate** uses the holders in the lifecycle replay before the journal began on December 21 at 01:23:25 UTC. It uses the latest total logged on a grant. It cannot see an intervening settings change or verify what a capacity read would have seen. Time without evidence of saturation is omitted, as are long read gaps and zero-total settings.

The journal lists occupants but not their states. Join those occupants to lifecycle events. A `started` without an idle turn marks a working turn or a coordinator self-build. A `redeemed` marks a launching reservation; a `started` with an idle turn marks a starting reservation until continuation or release. An identifiable grant without a recorded redemption is unredeemed as far as the log shows. A legacy grant lacks the redemption marker needed to make that distinction. If the lifecycle cannot identify a holder's state, or allows two holder kinds in the same second as the read, count the slot as unknown. These are states supported by the logs, not exact turn timings between reads.

## Holder shares by configured total

All holder columns show percentages. Self-builds count toward capacity but are separate from working turns because the coordinator's turn is not measured. The replay found no classified slot-seconds for launching or starting. `--intervals` below gives the counts and shares for each full interval, alongside the configured total. The default output also splits out waits exactly at the p90.

| Cohort | Evidence | Total | Full job-seconds | Occupied slot-seconds | Working | Self-build | Launching | Starting | Unredeemed | Legacy grant | Unknown |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | Journal | 4 | 11953 | 50568 | 81.76 | 3.06 | 0 | 0 | 0 | 14.99 | 0.19 |
| A | Journal | 6 | 26 | 338 | 100 | 0 | 0 | 0 | 0 | 0 | 0 |
| A | Journal | 10 | 228837 | 2408557 | 98.08 | 0 | 0 | 0 | 0 | 1.69 | 0.23 |
| A | Also full | 4 | 1053 | 4212 | 54.27 | 14.81 | 0 | 0 | 0 | 29.49 | 1.42 |
| A | Also full | 10 | 188 | 1880 | 90.64 | 0 | 0 | 0 | 0 | 7.45 | 1.91 |
| A | Early estimate | 6 | 21532 | 131556 | 97.06 | 0 | 0 | 0 | 0 | 2.94 | 0 |
| A | Early estimate | 12 | 11742 | 171442 | 94.24 | 0 | 0 | 0 | 0 | 5.76 | 0 |
| B | Journal | 4 | 20814 | 89170 | 93.57 | 0.75 | 0 | 0 | 0 | 5.44 | 0.24 |
| B | Journal | 10 | 170074 | 1773134 | 97.72 | 0 | 0 | 0 | 0 | 2.01 | 0.28 |
| B | Also full | 4 | 793 | 3172 | 69.26 | 9.68 | 0 | 0 | 0 | 20.05 | 1.01 |
| B | Also full | 10 | 126 | 1260 | 90.00 | 0 | 0 | 0 | 0 | 8.33 | 1.67 |
| C | Journal | 4 | 6710 | 28530 | 85.76 | 2.54 | 0 | 0 | 0 | 11.41 | 0.29 |
| C | Journal | 6 | 4271 | 25821 | 86.78 | 11.72 | 0 | 0 | 1.23 | 0 | 0.27 |
| C | Journal | 10 | 121445 | 1287711 | 98.63 | 0 | 0 | 0 | 0 | 1.17 | 0.19 |
| C | Early estimate | 6 | 34537 | 214094 | 97.29 | 0 | 0 | 0 | 0 | 2.71 | 0 |
| C | Early estimate | 12 | 29096 | 417542 | 95.30 | 0 | 0 | 0 | 0 | 4.70 | 0 |
| D | Journal | 4 | 12744 | 54328 | 93.19 | 1.46 | 0 | 0 | 0 | 5.04 | 0.31 |
| D | Journal | 10 | 16363 | 164970 | 97.68 | 0 | 0 | 0 | 0 | 1.99 | 0.33 |
| D | Early estimate | 6 | 7879 | 66320 | 99.89 | 0 | 0 | 0 | 0 | 0.11 | 0 |
| E | Journal | 6 | 13 | 169 | 100 | 0 | 0 | 0 | 0 | 0 | 0 |
| E | Journal | 10 | 11729 | 133382 | 99.86 | 0 | 0 | 0 | 0 | 0.12 | 0.02 |
| E | Early estimate | 6 | 2597 | 22371 | 99.85 | 0 | 0 | 0 | 0 | 0.15 | 0 |
| E | Early estimate | 12 | 4426 | 59181 | 100 | 0 | 0 | 0 | 0 | 0 | 0 |
| F | Journal | 6 | 13 | 169 | 100 | 0 | 0 | 0 | 0 | 0 | 0 |
| F | Journal | 10 | 11102 | 127112 | 100 | 0 | 0 | 0 | 0 | 0 | 0 |

## Reproduce the figures

Use the private snapshot copies named `snapshot.jsonl` and `wait-capacity/` in a scratch directory. Do not use live state. `sha256sum snapshot.jsonl` returns `136425aa5042690532fe6e974fc3196fddfdee44d39f0443678491cf80e34133`. `sha256sum wait-capacity/*.runs | sha256sum` returns `d50fe0a0177a1f9f9826d8b393286b0251d2e1a968719380509585861320b484`.

Save the replay below as `holders.py`. Run `python3 holders.py` for the tables or `python3 holders.py --intervals > intervals.txt` for one row per clipped read or early lifecycle interval per tail wait. Interval ends are exclusive. Each holder cell in the interval output is `count:percent` of the reported occupants. The replay checks the earlier study's full job-seconds for each cohort separately from the also-full intervals.

```python
from bisect import bisect_left
from collections import Counter, defaultdict
from datetime import datetime, timezone
from itertools import accumulate
from pathlib import Path
import json
import sys


def second(text):
    value = datetime.fromisoformat(text).timestamp()
    assert value == int(value)
    return int(value)


def utc(tick):
    return datetime.fromtimestamp(tick, timezone.utc).isoformat().replace('+00:00', 'Z')


def overlaps(times, begin, end):
    first = max(0, bisect_left(times, begin) - 1)
    stop = bisect_left(times, end)
    for left, right in zip(times[first:stop], times[first+1:stop+1]):
        if max(left, begin) < min(right, end):
            yield left, right, max(left, begin), min(right, end)


def percent(count, occupants):
    return f'{100 * count / occupants:.2f}'


lo = second('2026-12-20T16:01:42Z')
hi = second('2026-12-27T16:01:42Z')
columns = ('working', 'self', 'launching', 'starting', 'unredeemed', 'legacy_grant', 'unknown')
waiting, samples, changes = {}, defaultdict(list), defaultdict(list)
for raw in Path('snapshot.jsonl').open():
    if '"event":"collision"' in raw:
        continue
    row = json.loads(raw)
    at = second(row['at'])
    if at >= hi:
        continue
    event, project, ticket, job = (row[k] for k in ('event', 'project', 'ticket', 'job'))
    key = project, ticket
    state = None
    if event in {'startable', 'waiting', 'lapsed', 'revoked', 'launch_failed'}:
        waiting.setdefault(key, at)
    if event == 'granted':
        state = 'unredeemed' if row.get('grant_id') is not None or row.get('admission') else 'legacy_grant'
        begin = waiting.pop(key, None)
        if lo <= at and begin is not None:
            samples[project, job].append((at-begin, begin, at, key, job))
    elif event == 'redeemed':
        state = 'launching'
    elif event == 'started':
        state = 'starting' if row.get('terminal_turn') else 'self' if job == 'self' else 'working'
    if event in {'started', 'left'} or (event == 'freed' and row.get('withdrawn')):
        waiting.pop(key, None)
    if event not in {'seen', 'collision'}:
        changes[at].append((key, state, row.get('total') if event == 'granted' else None))

reads = {}
for file in sorted(Path('wait-capacity').glob('*.runs')):
    for raw in file.open():
        at, payload, deltas = raw.strip('\n').split('\t')
        tick = second(at)
        if tick >= hi:
            continue
        row = json.loads(payload)
        assert row['version'] == 2
        occupants = tuple((o['project'], o['ticket']) for o in row['occupants'])
        assert row['free_before'] == max(0, row['total'] - len(occupants))
        blocked = {(c['project'], c['ticket'], c['job'])
                   for c in row['candidates'] if c['exclusion'] == 'no_free_slot'}
        for tick in accumulate(map(int, deltas), initial=tick):
            if tick < hi:
                reads[tick] = row['total'], row['free_before'], occupants, blocked

observations, early, held = {}, {}, {}
first = min(reads)
total = None
for tick in sorted(changes.keys() | reads.keys()):
    at_tick = defaultdict(set)
    for key, state, setting in changes.get(tick, ()):
        if key in held:
            at_tick[key].add(held[key])
        if state is None:
            held.pop(key, None)
        else:
            held[key] = state
            at_tick[key].add(state)
        if setting is not None:
            total = setting
    if tick <= first:
        early[tick] = total, Counter(held.values())
    if tick not in reads:
        continue
    setting, free, occupants, blocked = reads[tick]
    if not setting or free:
        continue
    counts = Counter()
    for key in occupants:
        possible = at_tick[key] if key in at_tick else {held.get(key, 'unknown')}
        counts[next(iter(possible)) if len(possible) == 1 else 'unknown'] += 1
    observations[tick] = setting, counts, blocked


def percentile(group):
    return sorted(s[0] for s in group)[(9 * len(group) + 9) // 10 - 1]


cohorts = [
    ('A', 'new', 125, 18457, 13, 240816, 33274),
    ('B', 'design_round', 68, 30029, 7, 190888, 0),
    ('C', 'new', 212, 4126, 22, 132426, 63633),
    ('D', 'new', 50, 3187, 6, 29107, 7879),
    ('E', 'new', 20, 2597, 3, 11742, 7023),
    ('F', 'fix_round', 9, 11115, 1, 11115, 0),
]
times, early_times = sorted(reads), sorted(early)
summary, p90_only = defaultdict(Counter), defaultdict(Counter)
show_intervals = '--intervals' in sys.argv
if show_intervals:
    print('cohort wait wait_s source start_utc end_utc total occupants', *columns)
for label, job, n, q, members, observed_s, early_s in cohorts:
    group, = [g for (_, j), g in samples.items() if j == job and len(g) == n and percentile(g) == q]
    tail = sorted(s for s in group if s[0] >= q)
    assert len(tail) == members
    full_seconds = Counter()
    for index, (duration, begin, end, key, kind) in enumerate(tail, 1):
        intervals = []
        if begin < first:
            for left, _, a, b in overlaps(early_times, begin, min(end, first)):
                total, counts = early[left]
                if total and counts.total() >= total:
                    intervals.append((a, b, 'early', total, counts))
        for left, right, a, b in overlaps(times, begin, end):
            if right-left <= 60 and left in observations:
                total, counts, blocked = observations[left]
                source = 'journal' if (*key, kind) in blocked else 'also-full'
                intervals.append((a, b, source, total, counts))
        for a, b, source, total, counts in intervals:
            seconds = b-a
            full_seconds[source] += seconds
            values = {'full_s': seconds, **{k: counts[k]*seconds for k in columns}}
            summary[label, source, total].update(values)
            if duration == q:
                p90_only[label, source, total].update(values)
            if show_intervals:
                occupants = counts.total()
                cells = [f'{counts[k]}:{percent(counts[k], occupants)}' for k in columns]
                print(label, index, duration, source, utc(a), utc(b), total, occupants, *cells)
    assert (full_seconds['journal'], full_seconds['early']) == (observed_s, early_s), (label, full_seconds)

if not show_intervals:
    for name, table in [('all_tail', summary), ('p90_only', p90_only)]:
        print(name, 'cohort source total full_s holder_s', *columns)
        for (label, source, total), row in sorted(table.items()):
            counts = [row[k] for k in columns]
            occupied = sum(counts)
            print(label, source, total, row['full_s'], occupied, *(percent(c, occupied) for c in counts))
```
