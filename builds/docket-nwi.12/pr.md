## Summary

Tickets: docket-nwi.12
Design: None: nothing a user sees changes.

A slot granted to a build that doesn't start within 10 minutes goes to the next job in line. The project that let it lapse gets no more slots until its coordinator next reads capacity, so an absent coordinator can't keep taking slots it won't use.

```text
on a capacity read
  for each grant not working, still able to wait, at least 10 min old
    log lapsed · job back to waiting · slot freed · project paused
  a paused project ranks for neither its guaranteed nor a shared slot
  a read from that project's checkout (docket capacity) → log seen · pause lifted
  a read from the window (no project) never lifts a pause
```

The pause is its own small machine (`slots/pause.rs`): Open or Paused + GrantLapsed → Paused; Paused + CoordinatorRead → Open, logging seen once. History lines and fields are unchanged; `lapsed` and `seen` already existed in nwi.11's format.

Calls the build made:
- **A read lifts only a pause that existed before it.** Otherwise the read that lapses a grant would lift the pause at once and could re-grant the same job.
- **A grant whose ticket can no longer wait leaves without pausing,** per spec decision 23.

## Evidence

- **Core** (`slot_history.rs`): granted at 14:22, nothing at 14:31:59, then at 14:32 it logs `lapsed` and the next project's grant. Reads from the window or another project don't lift the pause; the paused project's own read logs `seen` once, then its grant. Also covered:
  - a paused project gets neither its guarantee nor a shared slot;
  - a grant that left before the read doesn't pause;
  - the seen line names the lapse that caused it;
  - the pause machine table (`slot_pause.rs`).
- **CLI** (`slots.rs`): a fake Herdr with two projects and a total of 1. A read from pear lapses apple's grant and grants pear; pear's reads don't lift apple's pause; apple's read logs `seen` once, then `granted`.
- **Mutation check:** with the expiry test forced to false, the CLI test fails.
- **Not verified:** the window doesn't rank slots yet, so its never-lifts rule is covered only in core.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** build slots, all projects

- **First read after install:** any grant already older than 10 minutes lapses and pauses its project until that project runs `docket capacity`.
- **Mixed binaries:** an older docket still running (for example the window on work_mac) treats `lapsed` as waiting and ignores pauses, so it could grant a paused project.
- **Builds lift pauses too:** `docket capacity` run from a build worktree has the project's prefix, so it counts as the coordinator's read.
- **Slow starts:** a launched build whose terminal stays idle for 10 minutes lapses and pauses its project. When it starts later, it's logged as an ungranted start with a warning.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
