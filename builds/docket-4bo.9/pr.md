## Summary

A draft spec for the remote side of the window, `docs/specs/remote.md`, linked from the main spec. It is a draft: merging it does not approve it for building. Decisions the owner already made are marked with their source; the rest are marked "proposal, needs owner".

```text
docs/specs/remote.md
├── Which machine am I using?      R1–R6   one window, Local | machine switch, what is per machine and what is GitHub's
├── Refresh and loss of contact    R7–R8   link states as a table: connected, refreshing, stale, not connected, far docket missing or too old
├── What happened to my click?     R9      action states: draft, sent, confirmed, not confirmed, refused, changed underneath
├── Far command contract           R10–R12 one snapshot command, one act command, versions, action ids, receipts
└── Coordinators and setup         R13–R14 far coordinators through Herdr; setup is local to each machine
```

From the owner's trial of the prototype: every screen names the machine it reads, pull request rows say they come from GitHub, and an empty Go list says why it is empty.

Owner decisions asked for (in the window):

| Question | Draft's recommendation |
| --- | --- |
| Where the machine switch goes (docket-q-093a04d915b62a91) | far left of the top bar, always visible, open on Local |
| May the remote side act as the owner (docket-q-48dafb09591d4c08) | yes, everything the local window can |
| Refresh machines not in view (docket-q-1601096354ca1efa) | yes, about every ten seconds, count on the switch |
| Add far repos from here (docket-q-53a3f1ed8a2dc0b5) | not at first |

Taken as the draft recommends unless the owner objects here: the receipt protocol that stops an action applying twice (R9, R12), launching a far coordinator separately from focusing it (R13a), and the open window asking the far docket to deliver notices (R13b).

## Evidence

- Nothing to try: a document only. The report proposes eight build slices, each ending in something the owner can try, starting with a read-only Local / work_mac switch in the real window.
- Only `docs/specs/remote.md` (new) and five lines of `docs/specs/docket.md` changed. JSON examples parse; the link resolves.
- Text guard passes for the changed documents (`python3 scripts/guard_text.py`, exit 0).

**Not verified:**
- The full gate does not pass on this branch, for a reason already on the integration branch and unrelated to this change: `repository_tickets_round_trip` fails on `tickets/docket-dnc.37.md`, which carries an old-style Go line published by records pull request 125. Fixing it needs an owner command first (owner step filed); the gate's steps after that test did not run.
- Nothing in the draft has been run. Crash recovery, far launch, read cost with several machines and notice delivery are for the slices' trials.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

A document. No code or behaviour changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
