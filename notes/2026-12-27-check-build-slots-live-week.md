# Build slots: first live week

Four of the five projects in the wait history missed the target of a slot-wait p90 under 10 minutes. Docket had the longest p90 at 4 h 2 min 10 s. Only form-engine met the target, at 23 s. The medians were all under 30 s.

The week starts at the merge of [#456](https://github.com/rpmessner/docket/pull/456), 2026-12-20 16:01:42 UTC, and ends just before 2026-12-27 16:01:42 UTC. The snapshot was taken at 16:05:57 UTC on December 27. The only live input was the wait history.

## Project totals

| Project (`project` in history) | Grants measured | Slot-wait median (s) | Slot-wait p90 (s) | Target met? | Starts measured | Go to start p90 (h) | Prior baseline (h) |
| --- | ---: | ---: | ---: | --- | ---: | ---: | ---: |
| docket (`docket`) | 414 | 28 | 14530 | No | 514 | 69.03 | 13.2 |
| skills (`sk`) | 277 | 0 | 3656 | No | 252 | 44.50 | 2.9 |
| dotfiles (`dot`) | 33 | 1 | 2597 | No | 33 | 17.36 | 1.4 |
| form-engine (`fe`) | 157 | 0 | 23 | Yes | 146 | 49.90 | None |
| foreman (`fm`) | 67 | 2 | 3187 | No | 51 | 45.83 | None |

A slot wait ends when Docket grants a slot. A Go to start sample ends when Docket records a start and has a Go timestamp. These are separate samples. A grant can go unused, and a start can occur without a grant. Continued turns do not add start samples. The project totals pool individual samples across job kinds before D13 computes the median and nearest-rank p90. Seconds are as reported. Hours are seconds divided by 3,600, rounded to two decimals.

The [spec's baselines](../docs/specs/build-slots.md#acceptance-checks) are from the first build after a Go mark in the prior study window, measured from effective Go. D13's totals also count later jobs from the original effective Go and include Go from before the live week. The totals alone do not show how much first starts slowed down. The closest comparison the history supports uses only the first recorded start per ticket whose logged effective Go and start both fall in the week:

| Project | First starts measured | First-start p90 (s) | First-start p90 (h) | Prior baseline (h) |
| --- | ---: | ---: | ---: | ---: |
| docket | 120 | 76686 | 21.30 | 13.2 |
| skills | 119 | 78835 | 21.90 | 2.9 |
| dotfiles | 18 | 33221 | 9.23 | 1.4 |
| form-engine | 21 | 134941 | 37.48 | None |
| foreman | 19 | 86953 | 24.15 | None |

All three projects with baselines were slower on that comparison too. The cohorts still differ: the earlier study used the original Go mark to select tickets and session logs to find starts. The history has the ranked Go timestamp and observed starts. Go to start includes time outside the slot queue, so the gap does not measure a scheduler slowdown on its own.

## D13 rows by job kind

Durations are whole seconds. A dash means D13 had no samples.

| Project | Job kind | Waits | Wait median | Wait p90 | Starts | Go to start median | Go to start p90 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docket | `new` | 125 | 107 | 18457 | 141 | 59812 | 129602 |
| docket | `design_round` | 68 | 187 | 30029 | 84 | 63653 | 155157 |
| docket | `fix_round` | 111 | 10 | 2337 | 156 | 161180 | 267081 |
| docket | `resume` | 35 | 0 | 1274 | 21 | 217945 | 304024 |
| docket | `step_up` | 16 | 0 | 59 | 9 | 217678 | 311233 |
| docket | `after_pick` | 59 | 474 | 4423 | 103 | 130380 | 256003 |
| dot | `new` | 20 | 9 | 2597 | 23 | 1245 | 40996 |
| dot | `fix_round` | 9 | 27 | 11115 | 9 | 5377 | 67192 |
| dot | `resume` | 4 | 0 | 1 | 1 | 176 | 176 |
| fe | `new` | 22 | 0 | 9 | 9 | 6991 | 940238 |
| fe | `design_round` | 37 | 0 | 0 | 27 | 68530 | 162798 |
| fe | `fix_round` | 17 | 0 | 0 | 18 | 13975 | 167430 |
| fe | `resume` | 64 | 0 | 349 | 65 | 101756 | 172260 |
| fe | `after_pick` | 17 | 0 | 0 | 26 | 140220 | 1132449 |
| fe | `self` | 0 | — | — | 1 | 515 | 515 |
| fm | `new` | 50 | 0 | 3187 | 26 | 113824 | 158761 |
| fm | `fix_round` | 10 | 433 | 2021 | 12 | 128386 | 165360 |
| fm | `resume` | 7 | 0 | 8 | 1 | 44432 | 44432 |
| fm | `self` | 0 | — | — | 12 | 52611 | 164519 |
| sk | `new` | 212 | 0 | 4126 | 167 | 55917 | 130999 |
| sk | `fix_round` | 49 | 60 | 1439 | 61 | 80347 | 184196 |
| sk | `resume` | 15 | 4 | 100 | 11 | 29635 | 309345 |
| sk | `step_up` | 1 | 0 | 0 | 1 | 218814 | 218814 |
| sk | `self` | 0 | — | — | 12 | 61255 | 79964 |

## Reproduce the results

Run from a private scratch directory, with Python 3.11 or later and the installed D13 command, `docket capacity report`. Copy the log without writing to the live data directory:

```sh
cp -- "${XDG_DATA_HOME:-$HOME/.local/share}/docket/wait-history.jsonl" snapshot.jsonl
sha256sum snapshot.jsonl
```

The snapshot used here had SHA-256 `136425aa5042690532fe6e974fc3196fddfdee44d39f0443678491cf80e34133`. A later copy can have a different digest because new lines have been appended.

D13 reads the whole file and groups by project and job kind. The script below preserves file order and ticket IDs so D13 can carry a wait that began before the week into an in-week grant. It labels all pre-window lines `before-window` so any samples that end before the week land in a separate row. It drops events at or after the end. A wait that has no grant before the end does not contribute to these percentiles. For totals, the script changes every job kind to `new` in the copy so each project has one group. The label does not mean only new starts. For the first-start comparison it also removes `go_at` from any start other than the first in-week start with in-week effective Go for a ticket. The script does not compute percentiles. Do not use the projected report's idle counter for the week: it includes time before the opening boundary.

Save this as `project-history.py`:

```python
from datetime import datetime
from pathlib import Path
import json
import sys

start = datetime.fromisoformat("2026-12-20T16:01:42+00:00")
end = datetime.fromisoformat("2026-12-27T16:01:42+00:00")
snapshot, kind, data = sys.argv[1:]
if kind not in {"per-kind", "per-project", "first-start"}:
    raise SystemExit("expected per-kind, per-project, or first-start")


def instant(value):
    return datetime.fromisoformat(value.replace("Z", "+00:00"))

folder = Path(data) / "docket"
folder.mkdir(parents=True, exist_ok=True)
first = set()
with Path(snapshot).open() as source, (folder / "wait-history.jsonl").open("x") as out:
    for raw in source:
        line = json.loads(raw)
        at = instant(line["at"])
        if at >= end:
            continue
        if at < start:
            line["project"] = "before-window"
        if kind == "first-start" and line["event"] == "started":
            go = line.get("go_at")
            ticket = line["project"], line["ticket"]
            if (at >= start and go and start <= instant(go) <= at
                    and not line.get("continued") and ticket not in first):
                first.add(ticket)
            else:
                line.pop("go_at", None)
        if kind != "per-kind":
            line["job"] = "new"
        print(json.dumps(line, separators=(",", ":")), file=out)
```

`per-project` produces the project totals. `per-kind` produces the raw rows beside them, and `first-start` produces the comparison. Each run uses a fresh directory for the projected file and D13's derived cache.

```sh
set -euo pipefail
for mode in per-project per-kind; do
    data=$(mktemp -d "$PWD/$mode-XXXXXX")
    python3 project-history.py snapshot.jsonl "$mode" "$data"
    XDG_DATA_HOME="$data" docket capacity report --json |
        jq -c '.rows[] | select(.project != "before-window")'
done
data=$(mktemp -d "$PWD/first-start-XXXXXX")
python3 project-history.py snapshot.jsonl first-start "$data"
XDG_DATA_HOME="$data" docket capacity report --json |
    jq -c '.rows[] | select(.project != "before-window") | {project, go_to_start}'
```

## Follow-up

Trace the long waits for docket's new starts and design rounds, skills' and foreman's new starts, and dotfiles' new starts and fix rounds. Check whether the waits coincide with full capacity, grant lapses, or gaps between reads before changing the ranking. Repeat the measurement after any fix. Add a date window and project rollup to `docket capacity report` so the next check does not need a scratch projection.
