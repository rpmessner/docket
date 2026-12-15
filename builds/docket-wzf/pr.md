## Summary

The spec for "agents must flesh out a ticket before it asks for your approval", with your seven answers recorded. Documentation only: no behaviour changes until the three build slices land.

```text
docs/specs/work-approval.md
  every new ticket answers six parts, in this order:
    For you · Why now · Touches · Leaves alone · How to check · Risk or cost · Visual change (Yes/No)
  refuse the write first   docket new / update / reopen exit non-zero, name every gap, show how to retry;
                           nothing incomplete is written, so the agent must call again correctly
  no Go on a title         Go cannot be granted to an incomplete ticket by any route (card, batch, command line);
                           tickets that already have Go, or inherit it, are unchanged
  backstop                 older or hand-written incomplete tickets stay visible on Work approvals,
                           gaps named, no Approve
  the card                 layout B: lead line, "Touches" and "Leaves alone" on shaded rows
  three build slices       1 shared check in core · 2 refusal at the command and at every Go grant · 3 the card
```

Your decisions, by question: all six parts (4f47…), chores the same six (8e9d…), reject the call so the agent retries (752f…, written), no draft bypass (b86d…), existing tickets visible and unapprovable (70ed…), realistic mockups requested (ae8e…, written), layout B (ac12…).

## Evidence

Nothing to try: a document. The mockups you chose from are in `builds/docket-wzf/design.html` (made-up tickets, current look; the Herdr look restyles the card when it is built).

- `scripts/gate.sh` exits 0 at the spec commit.
- The build read ten recent tickets against the six parts: none showed both "touches" and "leaves alone" on today's card, including the badge ticket that removed the colours.

**Not verified:** nothing is enforced yet. The three slices are filed in Backlog for your Go.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

🤖 Generated with [Claude Code](https://claude.com/claude-code)
