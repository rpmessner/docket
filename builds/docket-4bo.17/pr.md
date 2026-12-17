## Summary

Tickets: docket-4bo.17

Design: None: nothing a user sees changes.

When a pull request in another machine's project is merged or closed, that machine's coordinator is woken once with the URL, as it already is for ready work, and the alert here names the machine.

```text
far snapshot
  + recent outcomes: the 50 most recently updated closed or merged pulls (optional; older far dockets omit it)
window, per machine, store and project
  first good read        -> baseline, no wakes (also after every reconnect)
  later new closure (URL + closed time)
    -> one alert here naming the machine
    -> docket remote notify merged|closed URL
         far side rechecks: configured project, origin, GitHub state, closed time, head, live route
         routes through the initiative resolver (pull request 281)
         guarded paste; duplicates suppressed by the durable ID book; an uncertain send is never retried
```

Docket never merges on another machine.

## Evidence

- Before: the first fake-machine merged test failed on the missing snapshot URL. After: all 24 remote tests pass, including one merged paste across replay, a GitHub result that changes to closed, an initiative route change, and an uncertain paste with duplicate lookup; window tests cover reconnect baselines.
- `scripts/gate.sh` exited 0 (615 window tests).
- Not tried against work_mac: it has no real project using docket yet.

## Merge Danger

**Door:** two-way

**Blast Radius:** far wakes

Known limits: an outcome that falls out of the latest 50 closed pulls before it is seen is missed; the closed-time cutoff assumes the far clock is roughly right; one more GitHub read per far refresh.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
