## Summary

Tickets: docket-nwi.11
Design: None: nothing a user sees changes.

`docket capacity` ranks build slots across every configured project on each read and keeps a per-machine, append-only wait history. That gives a grant a place to live and lets a wait be measured.

```text
docket capacity
  load every configured project (refuse duplicate prefixes; caps for all; unset total → rank nothing)
  read pickup facts                                  # holds, questions, pulls: before the lock
  with machine lock <data_dir>/docket/wait-history.lock (wait ≤ 15 s)
    Herdr snapshot → running = ticket= terminals whose turn is working
    History::read  → replay each job through nwi.10's lifecycle machine
    rank (nwi.9)   → grants; a project capped at 0 gets no guarantee (your pick A)
    History::append new lines: startable, waiting, granted, started, freed, left
  JSON: + granted[] {ticket, project, job, slot, at, expires}
        + waiting[] {ticket, project, job, place, ahead[]}
        next = this project's live grants with no build terminal yet
  history unreadable, unsaved or lock busy → no grants, "Slots paused: history not saved (reason)"
```

## Evidence

- **Two readers, one free slot, one grant:**
  - in core, threads contend for the real file lock;
  - in the CLI, two real `docket capacity` processes run against a slow fake `hc`;
  - with the lock removed, both tests fail.
- **The 2026-12-18 jam, replayed** with a fake snapshot:
  - 4 working, 2 done and 2 idle terminals give running 4 and 4 grants;
  - 8 working give running 8 and no grant.
- **Every acceptance line has a test:**
  - each event writes its line;
  - parking releases a grant while running builds still count;
  - an unwritable history grants nothing and says so;
  - a cut-short last line is skipped;
  - a child ranks from its own filing day.
- **Mutations:** six deliberate breaks to the code each failed a test.
- **Live probe:** the build ran against real Herdr and real config, with the history in a scratch folder, so the real one was never touched. It took 2.0 s and showed total 8, running 8, no grant, and 12 waiting jobs with places. A second read appended nothing.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way. Revert the merge and delete `~/.local/share/docket/wait-history.jsonl`.

**Blast Radius:** build slots, every project on this machine

- **Grants don't lapse until nwi.12.** An unstarted grant holds its slot until it starts or leaves. `ready --go`, `stalled` and the `[docket] ready` notices still pick by the old per-read pass, so they can name a different ticket than the grant. Launching that other ticket starts it ungranted, while the grant keeps its slot.

  Coordinators should launch from `capacity next` until nwi.17 and S1 switch the queue to grants. A stuck grant ends when its ticket leaves (held, Go cleared, parked). nwi.12 has your Go and starts right after this merges.
- **Interim restart rule (coordinator's call):** a stopped build with no build terminal and an unclaimed ticket rejoins as a new start. That keeps today's restart behaviour. nwi.13's finishing ask replaces it, and a code comment names that ticket.
- **First read on a machine:** every running build is logged as started with `ungranted: true`, because the history starts at install.
- **Unlisted checkouts:** a checkout not in your repos list joins the rank with its own guaranteed slot, so scratch and test repos keep working.
- **Test isolation:** test sandboxes now set `XDG_DATA_HOME`, so tests can't write your real history.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
