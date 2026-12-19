## Summary

How many builds may run is the owner's number, and until he sets it docket says so instead of treating "no limit" as "unlimited". That reading put six builds on the machine at once (load 77), after which a coordinator invented its own limit of one.

```text
docket capacity --json, no global limit set
  status     "no limit configured"  ->  "global limit unset"
  remaining  (a number when a repo cap existed)  ->  null, always
  next       (ids)  ->  []            a null remaining never grants slots
with a limit: "available" / "limit reached" as before; 0 is a real limit (pauses dispatch)

running / ids   count distinct tickets: two terminals for one ticket use one slot
docket check    warns in the main checkout: "Global build limit unset. The owner can set it in Builds."
window          Builds control reads "Set build limit · N running" in the warning colour and opens the existing editor
                Go tab says "Approved work is waiting for a global build limit." when that is the only reason
```

No new JSON keys and none removed. No default is derived from the machine: the owner chose to set a number. README has the full JSON example.

## Try it

After the coordinator installs this, the bottom right of the window reads **Set build limit · N running** in amber. Click it and press + to choose how many builds may run. Until you do, no new builds start in any repo.

## Evidence

- **Before:** with no limit, `capacity --json` said `"no limit configured"` and offered every approved ticket in `next`; two terminals for one ticket counted as 3 running with one other build.
  **After:** `"global limit unset"`, `next: []`; the duplicate counts once (2); a repo-only cap cannot grant slots; `check` warns. CLI tests with fake snapshots.
- Rendered tests at 658 and 1198 open the editor from the new control and check the Go notice.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures:

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/8d5dae3e20b986f56725da5d03f1f4d8a9bf1adc/docket-0dt/before-pk-1198.png?raw=true) "Builds 1 · no limit configured" | ![after](https://github.com/rpmessner/docket/blob/8d5dae3e20b986f56725da5d03f1f4d8a9bf1adc/docket-0dt/after-pk-1198.png?raw=true) "Set build limit · 1 running"; the Go tab says why work waits |
| ![before](https://github.com/rpmessner/docket/blob/8d5dae3e20b986f56725da5d03f1f4d8a9bf1adc/docket-0dt/before-pk-658.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/8d5dae3e20b986f56725da5d03f1f4d8a9bf1adc/docket-0dt/after-pk-658.png?raw=true) narrow |

**Not verified:**
- Nothing ran against the real Herdr or the owner's real limit.
- Machine load is still not measured: capacity counts builds. Resource rules for builds (low priority, capped compiler jobs, one heavy suite at a time) belong in the dispatch brief template (skills repo) and in `scripts/gate.sh`, which is protected; neither is changed here.
- Found in review after this was opened: a ticket that cannot start because the limit is unset or reached still reads `unclaimed` and is not accounted, so coordinators would be told to act on work they may not start. Filed as docket-8oi. Merging this is safe; installing it waits for docket-8oi and the matching skills change.
- docket-cl2 (pull request 134) changes the same capacity code for scratch terminals; whichever merges second needs its conflict resolved.

## Merge Danger

**Door:** two-way

**Blast Radius:** large

Once installed, every coordinator in every repo stops starting new builds until the owner sets a number, because `next` is empty while the limit is unset. Running builds are not touched. Install this when the owner is at the window to set it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
