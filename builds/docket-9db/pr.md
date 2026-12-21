## Summary

Tickets: docket-9db

Design: None: nothing a user sees changes.

Adds `docs/specs/mac-routine.md`: how Mac checks run on work_mac and how selected skills and dotfiles fixes reach the Mac's own copies of those repos. The owner answered its five decisions (docket-q-ddb5dd960b58ed10) and approved the draft (docket-q-e713483e7be049a9).

```text
repo        this PC                                  work_mac
docket      owns tickets, builds, merges             docket coordinator runs requested checks only
skills      owns work, proposes ports                one agent checks and prepares picked ports
dotfiles    owns work, proposes ports                one agent checks and prepares picked ports

Mac check request (one ID per attempt, agent to agent by hc send)
  requested -> running -> reported            only reported satisfies the merge check
                       -> failed | abandoned
```

Only the request ID, revision and pass or fail come back; everything private stays on the Mac. Mac-specific changes merge only after CI and a passing work_mac result for that exact head.

## Evidence

- Builder check walked a request through a failed route, duplicate delivery, a stale SHA, an owner pause, cancellation and a received result.
- Documentation only; no private Mac names, paths or accounts in the text.
- The dry run (a file-watcher test on work_mac and one ported fix) follows after merge and is recorded on docket-9db.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

🤖 Generated with [Claude Code](https://claude.com/claude-code)
