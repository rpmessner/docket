## Summary

Tickets: docket-p9m.10
Design: None: nothing a user sees changes.

Merge order becomes data: a pull request can't merge while the ticket its branch names waits on an open ticket, in this repo or another, even with your Approve. Closing the blocker lets it merge with no new click and no new commit.

```text
merge_verdict(pull)
  exact or carried owner approval, live checks       (unchanged)
  + ticket named by the head branch has an open blocker (local, or foreign via the configured repos,
    read like docket ready)                          → blocked, approved false, blockers [ids]
  + a foreign blocker can't be read                  → unavailable (exit 1)
  records_only                                       exempt
  branch names no ticket                             no blocker check
```

```diff
 docket pull show --json
+  reason: "blocked", approved: false, approved_at: null
+  blockers: ["sk-vk9", …]      # only with blocked; version stays 1; exit 0 like other non-approvals
```

`docket pull show --help` now lists every reason, including `approval_carried` and `blocked`, with their extra fields.

## Evidence

- **Core:** 10 merge-order tests:
  - local and foreign blockers;
  - exact and carried approvals;
  - Rule 5 precedence for linked projects;
  - branches that name no ticket;
  - the records-only exemption.
- **CLI with fake `gh`:** one approved head whose foreign blocker goes open, then closed, then unreadable reads `blocked`, then `owner_approved`, then `unavailable`. Inverting the blocker condition fails the test. The 11 help tests pass.
- **verify-merge:** 71 receipt cases, 0 discrepancies. The Python, shell and Pi guards refuse `order-blocked` and `order-unreadable`, and allow the same pin in `order-closed`.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge approval

- **No guard change needed:** `blocked` isn't approved, so every guard already refuses it.
- **New refusals:** a pull request whose ticket has an open blocker now waits even when you've approved it. That includes a ticket left open after merge for your trial. Removing the dependency lets it through.
- **Live read:** the blocker check reads tickets live, so it isn't part of GitHub's head pin.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
