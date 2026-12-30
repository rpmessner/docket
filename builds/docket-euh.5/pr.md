## Summary

Approve becomes a plain one-click button on a ticket's own page, beside ⋯ on the right: your pick A.

```text
ticket footer
  undecided   [Not decided]                       [Chat] [Approve] [⋯]
  approved    [Approved]                          [Chat] [Do first] [⋯ Pause · Move to Backlog · Remove approval]
  via epic    ⋯ offers Approve separately instead of Remove approval
  Backlog     [Chat] [Approve]  (no ⋯ when nothing else applies)
  can't       reason under the status: "Can't approve yet. Missing: How to check."
  closed      no approval controls
```

Tickets: docket-euh.5
Design: docket-euh.5 docket-q-20458db13d73860e 3c4e2b8c2aad8d6d3fac092c582418dd5b2a14f5f7846164dad83d202b9a8a1b A: Approve beside ⋯ on the right
Visual change: docket-euh.5/direct-approve: one-click Approve on an undecided or Backlog ticket; a Backlog ticket has no ⋯ when nothing else applies
Visual change: docket-euh.5/ticket-actions: ⋯ holds Pause and Move to Backlog, plus Remove approval or Approve separately; closed tickets have no approval controls
Visual change: docket-euh.5/approval-refusal: a disabled Approve with its reason under the status

## Try it

Rebuild and relaunch the window. Open an undecided ticket you mean to approve and click **Approve** once. Reopen it: ⋯ offers **Remove approval**. On a ticket approved through its epic, ⋯ offers **Approve separately**. Tab reaches Approve and then ⋯; Down opens ⋯ and Escape closes it without closing the reader.

## Evidence

Captured: 461a96e40432d4f7cdd5ff3826fde0d6f8152b8a 821f9f739636b299907c1df36cb720db0c722000

Both sides come from regular builds in a private Sway session at 1600 × 1000, with made-up harbour tickets and the same isolated endpoints.

| Change | Before | After |
| --- | --- | --- |
| docket-euh.5/direct-approve | ![before](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/direct-approve/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/direct-approve/build-after.png?raw=true) |
| docket-euh.5/ticket-actions | ![before](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/ticket-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/ticket-actions/build-after.png?raw=true) |
| docket-euh.5/approval-refusal | ![before](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/approval-refusal/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/approval-refusal/build-after.png?raw=true) |

Other states, after: a Backlog ticket ![after](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/extras/build-backlog-after.png?raw=true), approved through its epic ![after](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/extras/build-inherited-menu-after.png?raw=true), closed ![after](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/extras/build-closed-after.png?raw=true), the undecided ⋯ menu ![after](https://github.com/rpmessner/docket/blob/b9008a7dd19ca4b2dabbdb5ac239a05476cbc74a/docket-euh.5/extras/build-undecided-menu-after.png?raw=true)

- A test of one-click approval failed on the old footer and passes on the new one.
- In the private session, Approve saved undecided and Backlog approvals, Remove approval by keyboard cleared a mark, and Approve separately saved one. Do first, Pause and Move to Backlog still open their existing forms. A disabled Approve wrote nothing.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Only the ticket reader's footer changes; what each approval records is the same. docket-euh.4 (Review desk buttons) and docket-8xg.3 (Triage) touch nearby window code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
