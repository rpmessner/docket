## Summary

Remote window, slice 3: your steps on another machine. From this window you can mark a far step Done (with an optional result) or Cannot do (with a reason) and see the history. Completing a step that belongs to an owner hold ends that hold on the far machine, as it does locally.

```text
work_mac tab > Your steps        same cards and buttons as Local: Copy, Add result, Cannot do, Done
  draft kept on this machine     survives restart and a dropped connection ("Draft kept here", no send button while offline)
  Sent -> Confirmed              "Confirmed · 2026-12-14 10:00 · Notice delivered"
  Sent, not confirmed            link dropped mid-send: Retry looks the request up; Send again only after the far side
                                 confirms it never arrived and the step is unchanged
  Refused / This step changed    the far step moved under you: review it again, your draft is kept

docket remote act                two new operations: step_done (result optional), step_cannot_do (reason required)
                                 same one-reservation-per-request machinery as answering questions (slice 2)
far side is still asked with exactly three verbs: snapshot, act, retire
an older docket on the far machine shows "Update docket on <machine> to see steps", not an empty tab
```

Also fixed for questions and steps: the Confirmed line showed a raw timestamp (`2026-12-14T15:00:03Z`); it now shows the window's local date and time.

Pull requests and Go on the far machine stay read-only (later slices).

## Try it

Needs docket updated on work_mac first (an older docket there cannot read the completed step records this writes). The four-step trial is in the report (`builds/docket-4bo.11/report.md`, "Try it"): create a held ticket and a step in a throwaway project on work_mac, then from this window add a result, drop the link, restart, send, and decline the second step with a reason.

## Evidence

- `remote act` in a scratch checkout: both operations, blank reason refused, duplicate request, changed payload, stale version, lookup, retire, late request, and the hold removed. Crash cases restore the on-disk state between reservation, publication and hold removal and restart the command: nothing is confirmed until the hold is provably gone.
- The window's action table is checked for all 88 state and event pairs; rendered tests at 658 and 1198 with a recording fake transport save and reopen drafts and requests.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures (all new screens):

| State | Capture |
| --- | --- |
| Draft kept while offline | ![draft](https://github.com/rpmessner/docket/blob/55e9b301008af295bf72cd65f7b80aba44be10b2/docket-4bo.11/1198-step-draft.png?raw=true) |
| Sent, not confirmed: Send again | ![unconfirmed](https://github.com/rpmessner/docket/blob/55e9b301008af295bf72cd65f7b80aba44be10b2/docket-4bo.11/1198-step-unconfirmed.png?raw=true) |
| Confirmed, with the result in history and a readable time | ![confirmed](https://github.com/rpmessner/docket/blob/55e9b301008af295bf72cd65f7b80aba44be10b2/docket-4bo.11/1198-step-confirmed.png?raw=true) |
| The step changed on the far machine | ![changed](https://github.com/rpmessner/docket/blob/55e9b301008af295bf72cd65f7b80aba44be10b2/docket-4bo.11/1198-step-changed.png?raw=true) |
| Narrow, refused | ![refused](https://github.com/rpmessner/docket/blob/55e9b301008af295bf72cd65f7b80aba44be10b2/docket-4bo.11/658-step-refused.png?raw=true) |

**Not verified:**
- Nothing ran against work_mac: no live link, real timing or real notice delivery. That is the owner's trial.
- A crash that leaves no provable completion stays "pending" until looked up; it is never replayed automatically.
- Seen in the captures and not changed: the far history shows only the date for the step and the full time on the Confirmed line.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Completed step records gain an optional `remote_id` field. A docket older than this one that reads the same records strictly may reject them, so every machine that shares step records must be updated before far steps are used. Local use is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
