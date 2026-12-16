## Summary

Tickets: docket-zoy

The three spec documents describe the window and commands as they are now, so agents that read them stop building against the old layout. Same method as the README in pull request 257: each statement about current behaviour was checked against the code; the build's report has the table.

```diff
 docs/specs/docket.md          Backlog contents and order, Work approvals groups ("Needs your decision", then Approved
                               with Waiting on you, Stuck, In hand), the footer's stalled count in place of a Stalled
                               section, pull requests ordered by what you can act on, tab and control names
 docs/specs/work-approval.md   "Awaiting approval" and the old group names
 docs/specs/pull-approval.md   the local Approve writes a receipt (no confirm question); the card says "Send back"
   kept: every decision, its number, its reasoning, question references and historical alternatives
```

## Evidence

Nothing to try: documentation only.


Captured: eec288ad173d71fe8b76806ec5befa78499f0633 5c02bf0e001c9279f9a7000e7b67d202e66c1f6b

- **Before:** the specs still described the old Backlog order, four approval headings, a Stalled section and oldest-first pull requests.
- **After:** 19 rows of corrected statements, each with supporting source lines, in the build report. A script compared against the base: only these three files changed, every numbered decision and question reference is intact, and local links still resolve.
- `scripts/gate.sh` exited 0.

**Not verified:** checked against code and tests, not by replaying every command or clicking through your real window.

**Found and left alone (the product differs from what the spec originally asked):** in Work approvals, a complete new ticket does not show its whole proposal before you approve it; you open the ticket to read it. The spec now describes what the window does. Filed separately as a question of whether you still want the proposal inline.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

🤖 Generated with [Claude Code](https://claude.com/claude-code)
