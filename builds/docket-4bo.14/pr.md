## Summary

Remote window, slice 2: questions on another machine can be answered from this window. Slice 1 (docket-4bo.10) was read-only.

```text
window (here)                               far machine (over Herdr)
  draft kept in a local file         --->   docket remote act --owner     one reservation per request id
  Send answer                               docket remote snapshot        (slice 1)
  reply lost?  Sent, not confirmed   --->   lookup by request id          answered? -> Confirmed, with the far time
               Retry                                                      absent and unchanged? -> Send again
  question changed under the draft          refused: stale version -> "This question changed. Review it again"
  done                               --->   docket remote retire
```

- The far side is asked with exactly three verbs: snapshot, act, retire. A retry competes for the same durable reservation, so one request can produce at most one answer; a committed answer is identified by its history ID and resulting version, never by text.
- Send again is offered only after the far side has confirmed the request never arrived and the question is unchanged.
- Drafts and pending requests live on this machine and survive a restart and a lost connection.
- A notice to the far agent that fails is separate from the answer: Resend does not add an answer.
- The same answer controls as Local. Pull requests and Go on the far machine stay read-only (slices docket-4bo.11 and docket-4bo.12).
- Question history entries made this way carry a new optional `remote_id`. `docs/specs/remote.md` has the wire examples.

## Try it

Needs this revision installed on both machines (work_mac first; see Merge Danger). Then: select work_mac → Questions, type an answer on a throwaway question and press Send answer. You should see Confirmed with a time. With the connection down you should see "Not connected" and "Draft kept here", and no Send button.

## Evidence

- **Before:** the far Questions tab said "Read only for now".
  **After:** scratch CLI test `overview_and_owner_actions` passes all five operations: required owner flag, duplicate request, changed payload, stale version, lookup, retire before a late act, no extra history on a notice resend, and recovery after a simulated crash between reservation and write.
- `lost_reply_and_retirement_survive_reopening`, `far_client_enumerates_only_three_verbs`, the 80 state/event pairs of the action table, and 7 rendered window tests pass.
- The merge guards (dotfiles hook, pi guard) do not read question history, so `remote_id` does not reach them; checked by reading both.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures. All states are new.

| State | Capture |
| --- | --- |
| Not connected: the draft stays, nothing to send | ![draft](https://github.com/rpmessner/docket/blob/79255995ddff1e3ef06b5191040debf741b5983b/docket-4bo.14/1198-draft.png?raw=true) |
| Sent, reply lost; the far side says it never arrived | ![unconfirmed](https://github.com/rpmessner/docket/blob/79255995ddff1e3ef06b5191040debf741b5983b/docket-4bo.14/1198-unconfirmed.png?raw=true) |
| Confirmed; the notice to the agent failed separately | ![confirmed](https://github.com/rpmessner/docket/blob/79255995ddff1e3ef06b5191040debf741b5983b/docket-4bo.14/658-confirmed.png?raw=true) |
| The question changed while a draft was open | ![changed](https://github.com/rpmessner/docket/blob/79255995ddff1e3ef06b5191040debf741b5983b/docket-4bo.14/658-changed.png?raw=true) |

**Not verified:**
- Nothing ran against the real work_mac: no real SSH timing, no live notice. The owner's trial is the check.
- The merge approval comparison tool reports every case as a mismatch on the integration branch too (docket-n19); it could not be used here. The installed guard was tested directly and enforces.
- The Confirmed line shows a raw timestamp (`2026-12-14T15:00:03Z`); it should read like the other times in the window. To fix in the next remote slice.
- A crash with no provable outcome can leave a request "Sent, not confirmed" indefinitely.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

A docket older than this revision may refuse to read a question whose history carries `remote_id`. Such entries are only written when a far answer is sent, so update every machine that reads a project before answering its questions from afar. Local answering is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
