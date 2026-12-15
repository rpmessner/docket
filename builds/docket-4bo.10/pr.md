## Summary

Slice 1 of the remote window: the real docket window gets a switch between Local and each Herdr machine, and reads the far machine. Nothing in this slice can write to the far machine.

```text
top bar:  [ Local 3 ] [ work_mac 2 ]                    project shortcuts, picker
            │
            └─ selected machine
                 Local     the window as before
                 work_mac  Questions · Pull requests · Go, read through Herdr
                             hc exec --on work_mac: docket remote snapshot --json   (the only far command)

link states (table + pure step, 30 state/event pairs tested)
  connected       "work_mac · read 3s ago"                                   Refresh
  stale           last rows kept, with their age
  not connected   "Not connected to work_mac for 12s. Showing what was read 1 min ago."   Retry
  missing / old   "Install docket" / "Update docket" on that machine, never an empty list
```

- New command line verb `docket remote snapshot --json` (versioned, read only), also in builds without the window.
- `docket ui --machine NAME` picks the starting machine; without it the window opens on Local.
- Each machine keeps its own project, tab, pins and history. Visited machines refresh about every ten seconds and the switch shows what waits on each. A count ends in `+` only when part of it could not be read.
- The far side uses the same tabs, badges, cards and top bar layout as Local. Every row names its machine and project; pull request rows say GitHub and whether they are approved on that machine; an empty Go list says why.
- `docs/specs/remote.md`: R3, R5, R7, R11 and R14a are now owner decisions with their question ids.

## Try it

After the coordinator installs this here:

1. On `work_mac`, in its docket checkout: `git pull`, then `cargo install --locked --path crates/docket-cli --no-default-features --force`. Nothing else changes there.
2. Here, the window opens on Local as before, with `Local` and `work_mac` at the far left of the top bar. Click `work_mac`: you should see "work_mac · read Ns ago" and its Questions, Pull requests and Go.
3. Compare a pull request with Local: same pull, labelled GitHub, with "Not approved on work_mac". The Go tab explains that Go marks stay on each machine.
4. Switch back and forth: each side keeps its own project and tab.
5. Disconnect the Mac from the network: expect "Not connected to work_mac for …" with Retry and the last rows with their age. Reconnect, press Retry.
6. If you skip step 1 you should see "Update docket", not an empty screen.

## Evidence

- **Before:** `docket remote` was an unknown command.
  **After:** the command line test reads a scratch checkout through it, refuses an unknown version, reports a missing config, and refuses `remote act`.
- `far_client_has_only_the_snapshot_verb`: the one adapter that runs commands on another machine was run against a recording fake; it can construct only the fixed snapshot command. A rendered test checks a local question stays open when the far side is selected.
- Link table: every state and event pair; a renamed or replaced machine cannot inherit a session or install an old reply.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator after the last wording change).

Made-up data, offscreen captures. Round 1 looked like a second app; round 2 made it match Local.

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/985ee1fb02babfc7b275075ff2a19291f0c87b02/docket-4bo.10/1198-before.png?raw=true) top bar without machines | ![local](https://github.com/rpmessner/docket/blob/985ee1fb02babfc7b275075ff2a19291f0c87b02/docket-4bo.10/1198-local.png?raw=true) Local selected: the switch at the far left |
| new | ![questions](https://github.com/rpmessner/docket/blob/985ee1fb02babfc7b275075ff2a19291f0c87b02/docket-4bo.10/1198-questions.png?raw=true) a far question: same card as Local, no answer controls |
| new | ![pulls](https://github.com/rpmessner/docket/blob/985ee1fb02babfc7b275075ff2a19291f0c87b02/docket-4bo.10/1198-pulls.png?raw=true) a far pull request: GitHub, and where it is approved |
| new | ![go](https://github.com/rpmessner/docket/blob/985ee1fb02babfc7b275075ff2a19291f0c87b02/docket-4bo.10/658-go.png?raw=true) empty far Go list at 658 wide |
| new | ![offline](https://github.com/rpmessner/docket/blob/985ee1fb02babfc7b275075ff2a19291f0c87b02/docket-4bo.10/658-offline.png?raw=true) not connected, with Retry |
| new | ![old](https://github.com/rpmessner/docket/blob/985ee1fb02babfc7b275075ff2a19291f0c87b02/docket-4bo.10/658-old.png?raw=true) far docket too old |

**Not verified:**
- Nothing ran against the real far machine: real timing, a real disconnect, Herdr's real error wording and live GitHub reads are for the owner's trial.
- The far side shows Questions, Pull requests and Go only. Ticket views, steps and answering come in later slices.
- "Not approved on work_mac" is drawn in the link colour but is not a link.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The top bar of the local window changes for every use: the machine switch takes the far left, and the window starts reading every configured Herdr machine it has visited about every ten seconds. With no machines configured only `Local` shows. The far machine is only ever read.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
