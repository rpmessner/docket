---
id: docket-nwi.71
title: "Notes-only pull requests run document checks, not the full gate"
type: chore
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-30
close_reason: "Dropped by the owner, not delivered"
stage: "build"
---

## For you
Pull requests that only change notes, docs or build records stop waiting an hour or more for a full code gate every time main moves.

## Why now
Tonight two notes-only research PRs (#638, #639) each waited 1 to 1.8 hours for full gates and were refused anyway when another merge moved main. Skills shipped document gates (sk-6r4.2, PR 420). A PR whose whole diff vs the base matches the base commit's `[document_gates]` in `.agents/closeout.toml` runs only those commands in gate, publish and regate. docket has to declare it.

## Touches
`.agents/closeout.toml` in docket: a `[document_gates]` table with paths (`notes/*.md`, `docs/*.md`, `builds/**/*.md`, per closeout.md "document gates"), an exclude for any file a test or `docket check` reads (for example spec files tests parse, fixtures and `tickets/`), and cheap commands (`docket check`, a markdown or link check if one exists).

## Leaves alone
The full gate for anything else, and how gates are queued.

## How to check
- A notes-only branch regates with only the document commands, and its receipt says docs_only.
- A branch that also touches code, or an excluded path, runs the full gate.
- Follow closeout.md "document gates".

## Risk or cost
Low: config only. The exclude list must cover every doc a test reads.

## Visual change
No

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
- 2026-12-27 user: Coordinator: once skills sk-6r4.5 merges, also declare [gate_preflight] commands = [fmt, clippy -D warnings, lint-floor] in .agents/closeout.toml, so cheap checks run before a gate slot. Do it here as a short round if nwi.71 hasn't merged yet; otherwise as a follow-up.
- 2026-12-27 user: [instruction 62d679285b4a] Yes: stop docket-nwi.71 at its clean commit, take its check out of the queue, keep the branch, and hold it with the reason "only serves closeout.py, which is being deleted". The accepted deletion covers it. Thanks for starting docket-n0r.17 on the new guides; note on sk-biw anything in them that did not work.
- 2026-12-27 user: [instruction 62d679285b4a acting] stopping nwi.71 at b6fbe99c
- 2026-12-27 user: Stopped at b6fbe99c6612072e551c5c89e957663d0909117f on chore/docket-nwi.71-document-gates (worktree kept); gate removed from the queue.
- 2026-12-27 user: [instruction 62d679285b4a done] gate tree 967853/967859/968810/969058 stopped by pid, none left; terminals t1052 t1055 closed; held; branch at b6fbe99c kept
