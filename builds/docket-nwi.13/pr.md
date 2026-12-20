## Summary

Tickets: docket-nwi.13
Design: None: nothing a user sees changes.

Every build now needs a slot grant and counts while it runs: fix rounds, resumes, model step-ups, the build after a design pick, design rounds and `--self` builds, not just new starts. Ready, capacity and stalled all read the same slot history, so they stop disagreeing.

```text
new starts, design rounds   join the queue by themselves when startable
                            (a design round while its design is missing, incomplete or not approved;
                             never while your pick is pending)
finishing work              docket slot ask <id> fix_round|resume|step_up|after_pick
                            refused unless a build exists (logged start, open build terminal or builds/<id>/report*.md)
                            ranks ahead of new starts
--self builds               docket slot self <id>  (needs a live grant; holds it as running)
                            docket slot release <id>, or freed on review or close
working turn with no grant  counts anyway, logged ungranted, warned
```

```diff
 docket ready --go --json   pickup
+  granted              a live grant: start it
+  waiting_for_slot     read from the history (place in stalled), not the old count
 docket capacity --json
+  free                 total − running − live grants ("remaining" unchanged for the launcher)
+  ungranted[]          turns working without a grant
 docket capacity (text)
+  Granted, not started: id (project), …
+  Started without a slot grant: id (project), …
 docket stalled
+  a briefed or claimed ticket waiting in line → waiting_for_slot, place N (was "stalled")
```

The interim rule from nwi.11 is gone. A stopped build no longer rejoins as a new start when its terminal closes; it waits for its coordinator's ask.

## Evidence

- **Core** (`slot_history.rs`, 21 pass):
  - a stopped build waits for the ask, and an ask with no build is refused with the exact copy;
  - a fix round in one project is granted ahead of a new start in another, then starts in its live terminal;
  - a report, terminal or review counts as a build, and a held ticket is refused;
  - a design round joins, reports with its pick pending, and rejoins after a send-back;
  - a self build takes and holds its grant, and is freed by release or by review;
  - an ungranted turn over the total counts and warns.
- **CLI end-to-end** (`slots.rs`, 24 pass; real binary, fake `hc`, sandboxed history):
  - an asked fix round reads `granted` while the new start behind it reads `waiting_for_slot`;
  - a build from before the history is asked through its `report.md`;
  - the self-build and release cycle;
  - a design round goes `needs_design`, then `granted` and into `next`;
  - two ungranted turns over a total of 1 both warn;
  - `free` subtracts a live grant;
  - a claimed, briefed ticket at place 3 reads `waiting_for_slot`, place 3.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** every project's launches

- **Skills is ready:** sk-vk9 has merged (skills PR 239). Dispatch reads the `granted` pickup, asks for build, round and step-up slots through `docket slot`, and releases its own slot at retire. It uses `docket slot` only once this docket is installed.
- **Merged with the tip:** this head merges the tip through #421. #414's grant notices and #418's grant totals are kept on every grant line, including those `docket slot ask` writes.
- **Behaviour changes:**
  - **Stopped builds stay stopped:** a stopped build doesn't come back as a new start; its coordinator must ask.
  - **Design rounds take slots by themselves:** they may be granted ahead of other new starts.
- **First read lists old builds:** builds started before the history existed show under `ungranted` until they end.
- **Window unchanged:** its Go queue still computes its own pickups, so design rounds show "Needs design approval" there until nwi.17.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
