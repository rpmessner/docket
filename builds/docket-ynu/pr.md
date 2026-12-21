## Summary

Tickets: docket-ynu
Design: None: nothing a user sees changes.

Spec only: what docket's needs-you list on Herdr's phone app does, for the owner's approval before any build. No product code changes.

```text
docs/specs/
  phone-inbox.md          the contract: the owner queue, answering questions and steps, Approve at the exact head shown,
                          and the owner-only input boundary
  phone-inbox.design.md   current transitions from the code, the proposed statechart, two flows, text captures
```

Owner decisions folded in, from docket-q-e57cc6a5d76ff1d7:
- Phone writes stay off on today's shared setup until the account and Herdr environment are proved owner-only.
- Pictured design questions are listed as needing you, with "Review in Docket on desktop" and no pick there.
- The spec doesn't rely on the phone app notifying you; that's unverified.

## Evidence

- A desktop probe confirmed docket can set a Herdr terminal's state (idle, blocked, working, error) and Herdr reports it, which is how the phone's Inbox would show "needs you".
- The statechart check passes all six rules. Only the two docs change against 9d4c274f; links resolve.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at ff3c2f21 on base 9d4c274f.
- Nothing to try: it's a spec.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

Docs only. Implementation tickets come after spec approval.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
