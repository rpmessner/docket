# Why build-slot waits ran long in the first live week

Docket, skills, dotfiles, and foreman missed the 10-minute slot-wait p90 target because jobs mostly waited behind occupied slots. At recorded reads, Docket usually had no slot to give. When a slot opened but a tail job still waited, another job usually took it. Unused grants and pauses made some waits longer, but do not explain the six tails. The evidence does not support changing the rank order first.

This is the same UTC week as docket-nwi.22: December 20 at 16:01:42 through December 27 at 16:01:42, exclusive. A wait sample ends at the grant, not at redemption or start. An unused grant still ends a sample. A later grant can end a second wait for the same ticket. Grants that never happen do not enter these percentiles. The project p90s reproduced with `docket capacity report`: docket 14,530 s, skills 3,656 s, dotfiles 2,597 s, foreman 3,187 s, and form-engine 23 s.

## What held up each tail

The tail includes every grant at or above the nearest-rank p90, including ties. For each of the four projects that missed the target, at least 95% of its all-job tail time covered by reads at most 60 seconds apart was full before rank. The six job-kind tails below show where that time went.

Time below is in job-seconds. Ten jobs waiting for one second contribute ten seconds. The table assigns time between reads to the earlier observation when they are at most 60 seconds apart. It puts longer gaps and time before the first capacity snapshot in separate columns. The journal starts December 21 at 01:23:25 UTC.

| Project and job | Grants | p90 (s) | Tail grants | Full before rank | Others got the free slots | Project paused | Total set to zero | Read gaps | Before journal |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Docket new | 125 | 18,457 | 13 | 240,816 | 8,481 | 2,727 | 777 | 22,131 | 40,158 |
| Docket design round | 68 | 30,029 | 7 | 190,888 | 7,421 | 1,019 | 259 | 17,213 | 0 |
| Skills new | 212 | 4,126 | 22 | 132,426 | 4,165 | 0 | 424 | 14,936 | 84,285 |
| Foreman new | 50 | 3,187 | 6 | 29,107 | 1,125 | 0 | 0 | 446 | 7,879 |
| Dotfiles new | 20 | 2,597 | 3 | 11,742 | 8 | 0 | 0 | 0 | 10,465 |
| Dotfiles fix round | 9 | 11,115 | 1 | 11,115 | 0 | 0 | 0 | 0 | 0 |

- **Docket new.** At the p90, 17,522 of 18,457 seconds had no free slot before rank. Another 212 seconds followed reads where other jobs took the openings. A lapse pause accounted for the remaining 723 seconds. Earlier lifecycle events also account for 33,274 of the 40,158 tail seconds before capacity snapshots began.
- **Docket design round.** At the p90, 26,487 of 30,029 seconds had no opening at rank. Other jobs filled openings for 1,016 seconds. The account also has 2,459 seconds in longer read gaps and 67 seconds of lapse pause. Design rounds rank as new work, but there was no slot to rank for during most of this wait.
- **Skills new.** At the p90, 4,014 of 4,126 seconds had no opening at rank. Other jobs took the available slots for the other 112 seconds. The earlier lifecycle events support full capacity for 63,633 of 84,285 tail seconds before capacity snapshots began. No p90-tail seconds were attributed to a project pause at covered reads.
- **Foreman new.** The p90 splits into 3,123 seconds full and 64 seconds where other jobs got the slots. The lifecycle replay supports full capacity for all 7,879 tail seconds before the journal. Foreman recorded no lapsed grants in the week.
- **Dotfiles new.** The 2,597-second p90 sample predates capacity snapshots. The lifecycle replay counts at least as many holders as the last logged total throughout those 2,597 seconds. It also accounts for 7,023 of 10,465 pre-journal tail seconds across the three tail samples. Later snapshots show nearly all covered tail time was already full before rank.
- **Dotfiles fix round.** The one tail sample waited 11,115 seconds. Every covered interval had zero free slots before rank. Finishing priority could not help without an opening, and the other eight fix-round waits do not set this nine-sample p90.

The lifecycle replay before the first capacity snapshot counts holds in the wait log and uses the latest total carried by a grant. It supports saturation but cannot see a settings change between grants or infer failed and unchanged reads. The remaining pre-journal time is unresolved, not evidence of idle capacity. At covered reads no tail time was attributed to a repo cap, disabled lending, or a collision refusal. Unscored collision claims in the snapshots are not refusals; the replay uses the recorded exclusion.

## Why lapses and read gaps are secondary

In-week grants lapsed 17 times for docket, four for skills, once for dotfiles, and never for foreman or form-engine. All recorded lapses appeared within 606 seconds of grant. A project pause can outlast the grant: the longest recorded lapse-to-`seen` intervals were 1,222 seconds for docket, 2,392 for skills, and 247 for dotfiles. Only docket's covered p90-tail intervals show `project_paused`. Even there, a pause marking does not mean a slot would have been free without the pause.

The wait clock ends before the coordinator acts on the grant. Where `redeemed` was logged, grant-to-redemption p90s were 90 s for docket (146 records), 79 s for skills (97), 76 s for dotfiles (15), and 81 s for foreman (6). Across their observed starts after a grant, none took 600 seconds to show up. These are observed outcomes, not proof of when a coordinator saw a notice. Slow redemption can hold a slot another job could use. The recorded lapses and redemption times do not explain hours of these jobs' own pre-grant waits.

The week contains 116,436 distinct capacity-read seconds and 19 gaps longer than 60 seconds between them. For the six cohorts, the adjacent reads on both sides of every contributing gap report no free slot for the job, except for one skills new start. Its preceding read was full, and it got a grant on the next recorded read 126 seconds later. The gap may have delayed it by up to 126 seconds; the history cannot date the release between those reads. Other gaps could hide unobserved changes in occupancy. The journal includes unchanged polls, but it is not a log of failed calls and says nothing about read cadence before the first snapshot.

## What to try first

1. **Measure and reduce sustained saturation during peak demand.** Compare the same tails at each configured total and break full slots down by working turns, starting or launching reservations, and grants not yet redeemed. Compare time at capacity with the busiest approval and finishing bursts. If working turns dominate, test spreading the bursts before asking the owner to trial a different total. If reservations dominate, shorten the reservation path instead. This targets the largest measured source of delay without giving one waiting job another's place.
2. **Follow up on unused grants.** Trace delivery and coordinator readiness for the 22 lapses before tuning expiry. Record notification and redemption times separately. Focus on projects that remain paused after a lapse. A faster response would stop unused grants from holding slots and reduce pauses, especially for docket. It will not make a full set of working turns release sooner.
3. **Keep capacity-read coverage and report gaps.** Report failed or missing observations separately from full reads so the next study does not have to infer the first day from grants. Investigate poll latency when a gap ends with a grant. The observed gaps do not warrant changing the read-on-rank design by themselves.

Repeat the one-week grant-cohort p90 after each change. Keep the same job split, report the configured total and time full, and also count waits still open at cutoff. Change rank tiers only if a later trace shows eligible jobs repeatedly losing real openings to the wrong work.

## Reproduce the evidence

Use private copies named `snapshot.jsonl` and `wait-capacity/` in a scratch directory. The wait snapshot is the docket-nwi.22 input, SHA-256 `136425aa5042690532fe6e974fc3196fddfdee44d39f0443678491cf80e34133`. The capacity files are dated December 21 through December 27, 2026. Events and read deltas at or past the cutoff are ignored. Do not run against live state. The [build-slot spec](../docs/specs/build-slots.md) defines the pause, guarantee, and lending rules.

To check the baseline, use docket-nwi.22's `project-history.py` with its `per-project` and `per-kind` modes. Each mode needs a fresh data directory. For each, run `XDG_DATA_HOME="$data" docket capacity report --json` and omit `before-window`. To join the original wait samples to the capacity reads, save the following as `replay.py` and run `python3 replay.py` in the scratch directory. The replay prints aggregates only. It uses the last capacity read in each second and the last lifecycle state in each second for the early occupancy estimate.

```python
from bisect import bisect_left
from collections import Counter, defaultdict
from datetime import datetime
from itertools import accumulate
from pathlib import Path
import json


def second(text):
    value = datetime.fromisoformat(text).timestamp()
    assert value == int(value)
    return int(value)


def p90(values):
    return sorted(values)[(9 * len(values) + 9) // 10 - 1]


lo = second('2026-12-20T16:01:42Z')
hi = lo + 7 * 86400
kinds = [('docket', 'new'), ('docket', 'design_round'), ('sk', 'new'),
         ('fm', 'new'), ('dot', 'new'), ('dot', 'fix_round')]
wait, held, total, active, pauses = {}, set(), None, {}, {}
samples, by_project, attempts, end_pauses = (defaultdict(list) for _ in range(4))
ledger = {}
for raw in Path('snapshot.jsonl').open():
    if '"event":"collision"' in raw:
        continue
    row = json.loads(raw)
    at = second(row['at'])
    if at >= hi:
        continue
    e, p, t, j = (row[k] for k in ('event', 'project', 'ticket', 'job'))
    if e in {'startable', 'waiting', 'lapsed', 'revoked', 'launch_failed'}:
        wait.setdefault(t, (at, j))
    if e == 'granted':
        total = row.get('total', total)
        held.add(t)
        began = wait.pop(t, None)
        active[t] = [at, row.get('grant_id'), None, None, None]
        if lo <= at:
            attempts[p].append(active[t])
            if began:
                start, previous_kind = began
                if (p, j) in kinds:
                    assert previous_kind == j
                sample = (at-start, start, at, t, j)
                samples[p, j].append(sample)
                samples[p, 'all'].append(sample)
                by_project[p].append(at-start)
    if e == 'redeemed' and t in active:
        assert row.get('grant_id') == active[t][1]
        active[t][2] = at
    if e in {'started', 'lapsed', 'revoked', 'launch_failed', 'left', 'freed'}:
        if attempt := active.pop(t, None):
            attempt[3:] = at, e
    if e == 'started':
        held.add(t)
    if e in {'freed', 'left', 'lapsed', 'revoked', 'launch_failed', 'owner_paused'}:
        held.discard(t)
    if e in {'started', 'left'} or (e == 'freed' and row.get('withdrawn')):
        wait.pop(t, None)
    if e == 'lapsed':
        pauses.setdefault(p, at)
    if e == 'seen' and p in pauses:
        began = pauses.pop(p)
        if lo <= began:
            end_pauses[p].append(at-began)
    ledger[at] = total is not None and len(held) >= total

reads = {}
for file in sorted(Path('wait-capacity').glob('*.runs')):
    for raw in file.read_text().splitlines():
        at, payload, deltas = raw.split('\t')
        if second(at) >= hi:
            continue
        row = json.loads(payload)
        assert row['version'] == 2
        candidates = {(c['ticket'], c['job']): c['exclusion'] or 'granted'
                      for c in row['candidates']}
        for tick in accumulate(map(int, deltas), initial=second(at)):
            if tick < hi:
                reads[tick] = (row['total'], row['free_before'], candidates)


def overlaps(times, a, b):
    i = max(0, bisect_left(times, a)-1)
    stop = bisect_left(times, b)
    for left, right in zip(times[i:stop], times[i+1:stop+1]):
        if (seconds := min(right, b)-max(left, a)) > 0:
            yield left, right, seconds


times, events = sorted(reads), sorted(ledger)
print('read seconds', len(times), 'gaps >60s', sum(b-a>60 for a,b in zip(times,times[1:])))
for p, values in sorted(by_project.items()):
    grants = attempts[p]
    redemption = [r-a for a, _, r, _, _ in grants if r is not None]
    starts = [b-a for a, _, _, b, e in grants if e == 'started']
    lapses = [b-a for a, _, _, b, e in grants if e == 'lapsed']
    print(p, 'p90', len(values), p90(values), 'grant outcomes', dict(Counter(g[4] for g in grants)),
          'redemption n/p90/max', len(redemption), p90(redemption), max(redemption),
          'observed start n/p90/max', len(starts), p90(starts), max(starts),
          'lapse max', max(lapses, default=None), 'pauses', sorted(end_pauses[p]))

for p, j in kinds + [(p, 'all') for p in ('docket', 'sk', 'fm', 'dot')]:
    group = samples[p, j]
    q = p90([d for d, *_ in group])
    durations, replay, gap_edges = Counter(), 0, Counter()
    tail = [sample for sample in group if sample[0] >= q]
    for d, a, b, t, kind in tail:
        dist = Counter()
        early = 0
        if a < times[0]:
            stop = min(times[0], b)
            dist['before journal'] += stop-a
            early = sum(s for l, r, s in overlaps(events, a, stop) if ledger[l])
            replay += early
        for l, r, s in overlaps(times, a, b):
            total, free, candidates = reads[l]
            reason = candidates.get((t, kind), 'absent')
            if r-l > 60:
                gap_edges[(reason, reads[r][2].get((t, kind), 'absent'))] += s
                reason = 'gap'
            elif reason == 'no_free_slot':
                reason = 'others granted' if free else 'zero total' if total == 0 else 'full'
            dist[reason] += s
        assert sum(dist.values()) == d
        durations.update(dist)
        if d == q:
            print(p, j, 'p90 sample', dict(dist), 'pre-journal full', early)
    print(p, j, 'n/p90/tail', len(group), q, len(tail), dict(durations),
          'pre-journal full', replay, 'gap edges', dict(gap_edges))
```
