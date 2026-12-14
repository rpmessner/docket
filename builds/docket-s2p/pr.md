## Summary

A ticket that needs the owner's decision now shows up where he decides, with buttons. Since docket-dnc.45 a new ticket without an approved epic started in Backlog and the Go tab could never show it; the owner had to paste a command into a terminal to approve one.

```text
Go tab
  New, needs your decision          <- new section, counted in the Go badge and the project badge
    <id> · <type>
    <title>                         click to read it
    <first line of why>
    [ Approve ]  [ Keep in Backlog ]
  Ready / Stalled / Approved        as before

a Backlog ticket is "new" unless one of:
  the owner kept it            new owner record <git common dir>/docket/kept/<id>
  the owner parked it          a dated park note (owner: Backlog, Go removed, park-unmarked, epic parked)
  it carries approval
```

- **Approve** reopens the ticket and marks it Go (the existing Mark go effect). **Keep in Backlog** records the decision; the ticket leaves the section and stays on the Backlog tab. Both offer Undo.
- No third state: a new ticket is still in Backlog for building, the queue and `ready --unmarked`.
- When new tickets arrive, one desktop notification and one `[docket] needs your decision in Go: …` line per batch.
- Agents get no new power: only the owner's window can approve or keep. No new command, no ticket file format change.
- Spec decision 36 and the README updated.

## Try it

After the coordinator installs this, open docket → Go. You should see **New, needs your decision** at the top with this repo's waiting tickets (for example the park-a-project ticket and the local setup ticket), and a count on the Go tab and on the docket project button. Click a title to read it. **Keep in Backlog** drops the count by one; **Undo** brings it back. **Approve** starts real work, so use it only on something you want built.

## Evidence

- **Before:** with two new tickets filed, the rendered badge stayed at 1 and the recording Herdr received no line.
  **After:** `new_backlog_decisions` at 658 and 1198, `new_backlog_decisions_survive_reload_and_undo`, and `new_decision_batch` (one notification and one line across two refreshes) pass.
- Upgrade case: agent-filed Backlog tickets with only "Deferred by request" count as new; tickets parked by the owner or by `park-unmarked` do not.
- A keep and an approval racing each other are checked under the lock; tested.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures:

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/eb2d42b63917337cab57c20095c63ee83aba92d0/docket-s2p/s2p-before-1198.png?raw=true) Go badge 1; the new ticket is nowhere on the tab | ![after](https://github.com/rpmessner/docket/blob/eb2d42b63917337cab57c20095c63ee83aba92d0/docket-s2p/s2p-after-1198.png?raw=true) the new ticket leads the tab; Go and project badges read 2 |
| ![before](https://github.com/rpmessner/docket/blob/eb2d42b63917337cab57c20095c63ee83aba92d0/docket-s2p/s2p-before-658.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/eb2d42b63917337cab57c20095c63ee83aba92d0/docket-s2p/s2p-after-658.png?raw=true) narrow: the Decisions tab carries the count too |

**Not verified:**
- Not tried on the owner's real window or real tickets; the owner's trial after install is the check.
- The New rows put their buttons under the text and the older rows beside it, and "Mark all go" sits above the New section although it does not apply to it. Left for the Go tab wording and layout pass in docket-akf.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every repo's Go tab and badges change at once: agent-filed Backlog tickets that were never decided start counting and send one notice per project on first sight. Nothing is approved or moved by itself.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
