---
id: docket-nwi.2
title: "What Jev can score, at what cost, and whether it runs locally"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:research"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "Jev fits model choice and size buckets; unblock value comes from dependency edges; text leaves the machine (no self-hosted Jev)."
---

## For you
Research: what Jev can score for us, at what cost and speed, and whether it can run locally.

## Why now
A decision on the build-slot map (docket-nwi).

## Touches
Nothing: this ticket records a decision.

## Leaves alone
Code. Decisions only.

## How to check
The answer is noted here and summarised on the map.

## Risk or cost
One session.

## Visual change
No

## Details

### Question
Find out what TypeSafe Jev offers for scoring tickets: its primitives (Choice, Noul, Score), latency and price per call, rate limits, the data terms for text sent to it, and whether a local Jev-compatible server (e.g. laya-serve, which pi-jev's PI_JEV_BASE_URL supports) can run on this machine. Read how pi-jev-route uses Jev to pick a model for a task, and its audit console, as prior art. Check what the installed pi-jev packages expose (~/.pi/agent/npm/node_modules/pi-jev*, @each1024/pi-jev-route). Sources: TypeSafe's docs, the packages' READMEs and code.

## Notes
- 2026-12-18 user: Research done: builds/docket-nwi.2/report.md. Jev is one POST /v1/systemone call with Choice, Score and Noul questions, about 0.1-0.25 s and about $0.0001 per ticket. Calibration is claimed but unpublished; score magnitudes are weakly calibrated and Jev can't count. No training on request content without consent; standard accounts have no stated retention period (deletion on request), zero retention is enterprise-only. Jev can't be self-hosted; laya-serve speaks the same API locally but is a different model that needs fine-tuning. Prior art pi-jev-route: two Choices plus a 3-level Score per dispatch, fallback below confidence 0.55, a 5 s deadline, and it logs only a task hash. Fit: model needed = good (Choice); build size = described buckets only; unblock value = count it from dependency edges in code, not Jev. Risks: text leaving the machine, unproven calibration, self-steering ticket text, version drift (pin the model and store its ID with each score).
