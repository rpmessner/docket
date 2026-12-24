---
id: docket-nwi.57
title: "Docket commands read the whole 660 MB slot history: up to 9 seconds and 2 GB each"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-24
close_reason: "merged #580 as 817b4155200cfae0b94d04d05acab84165a58a85"
stage: "end"
---

## For you
Docket commands answer quickly and stop using gigabytes of memory, so the desktop stays responsive while builds run.

## Why now
The owner reported the desktop freezing on 2026-12-23. Measured at about 22:55 EST with the installed docket (one run each, on a busy machine):
- `docket capacity --json`: 9.4 seconds of processor time, 2239 MB peak.
- `docket ready --go --json`: 3.4 seconds, 2212 MB peak.
- `docket show --json`: under 0.1 seconds, 20 MB.

`~/.local/share/docket/wait-history.jsonl` is 660 MB and 227345 lines, and grew about 15 MB in two and a half hours. Each command line read parses the whole file. Coordinators, the launcher and the chat run these commands constantly, often two at once, at normal priority. 24 GB was in swap.

## Touches
- `crates/docket-core/src/slots/history.rs`: `History::read` loads the whole file. The window already reads only new lines through `Cursor`; command line reads start over each time.
- Find out what makes each line about 3 KB, and how much old history slot decisions need.

## Leaves alone
Slot decisions and their order, and the history needed by the slot week that runs to 2026-12-27 (docket-nwi.22). Never delete old lines without keeping a copy.

## How to check
- On a copy of the 660 MB file, `docket capacity --json` and `docket ready --go --json` each finish in under 1 second and stay under 200 MB.
- They print the same results as before on that copy.
- Two writers at once lose no lines.

## Risk or cost
Medium: slot grants are worked out from this file, so a wrong summary could grant or drop a slot.

## Visual change
No
