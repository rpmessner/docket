## Summary

Replaces pull request 140: this branch holds its commits (docket-0dt), merged with the integration branch, plus docket-8oi on top.

Two things together. The number of builds that may run is the owner's, and until he sets it docket says so instead of treating "no limit" as "unlimited" (docket-0dt). And approved work that cannot start because of that limit has a name, "waiting for a slot", so nothing reports it as stalled and no coordinator is told to act on work it may not start (docket-8oi).

```text
docket capacity --json, no global limit set
  status "global limit unset", remaining null, next []     (was "no limit configured" with every ticket in next)
  0 is a real limit (pauses dispatch); two terminals for one ticket use one slot
  excluded.waiting_for_slot   new count, beside held and building

docket ready --go --json     approved, could start, but outside capacity.next
  "pickup": "waiting_for_slot", "why": "limit_unset" | "limit_reached"      (was "unclaimed")
docket stalled --json        "accounted": {"kind": "waiting_for_slot", "why": ...}    not a problem, exit 0
  a stopped build turn still wins over a slot wait; unknown liveness never becomes a wait

window
  Builds control   "Set build limit · N running" in the warning colour, opens the existing editor
                   with a limit: "Builds 1/1 · Go waits: limit reached"
  Go tab           row reads "waiting for a slot"; "Set the build limit in Builds." when unset; no Stalled section, no late notice
  Board            the card moves from Ready to Blocked: "Builds: set limit" or "Waiting for a slot"
```

No default is derived from the machine. No new stored records or settings.

## Try it

After the coordinator installs this, the bottom right of the window reads **Set build limit · N running** in amber, and approved tickets that are not yet building read **waiting for a slot**. Click the control and press + to choose how many builds may run. Until you do, no new builds start in any repo; builds already running continue.

## Evidence

- **Before** (docket-0dt alone): a ticket blocked only by the limit read `unclaimed`, showed under Stalled with "no build, open question, owner step, hold or pull request", and the coordinator was notified about it.
  **After:** `waiting_for_slot` in all three commands and the window; tested for unset, global limit full, repo limit full, room available, overflow in priority order, and Herdr unavailable.
- Rendered tests at 658 and 1198 (`pickup_rows`).
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures:

| Before (docket-0dt alone) | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/88fa2d002cd9c3fdf4950955d1a9de2894b65377/docket-8oi/before-go-1198.png?raw=true) test-4 is listed as Stalled and the coordinator was told | ![after](https://github.com/rpmessner/docket/blob/88fa2d002cd9c3fdf4950955d1a9de2894b65377/docket-8oi/after-go-1198.png?raw=true) test-4 reads "waiting for a slot" with what to do; no Stalled section |
| ![before](https://github.com/rpmessner/docket/blob/88fa2d002cd9c3fdf4950955d1a9de2894b65377/docket-8oi/before-board-658.png?raw=true) narrow Board | ![after](https://github.com/rpmessner/docket/blob/88fa2d002cd9c3fdf4950955d1a9de2894b65377/docket-8oi/after-board-658.png?raw=true) "Export the weekly report" sits in Blocked: "Builds: set limit" |
| new | ![after](https://github.com/rpmessner/docket/blob/88fa2d002cd9c3fdf4950955d1a9de2894b65377/docket-8oi/after-full-1198.png?raw=true) with a limit of 1 reached: "Builds 1/1 · Go waits: limit reached" |

**Not verified:**
- Nothing ran against the real Herdr or the owner's real limit.
- The limit is read at the moment of each command, not reserved: two coordinators reading at the same instant can both see one free slot.
- Machine load is still not measured; capacity counts builds.
- Seen in the captures and left for docket-akf.1: a held ticket's Board card sits in the Ready lane; "Agent's next step: Resume ..." boilerplate.

## Merge Danger

**Door:** two-way

**Blast Radius:** large

Once installed, every coordinator in every repo stops starting new builds until the owner sets a number. The skills repo already accepts the new values (its pull request 70 is merged). Install when the owner is at the window to set the limit.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
