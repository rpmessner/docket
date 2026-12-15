## Summary

A design document, `docs/specs/pull-approval.md`, for what the Approve button on a pull request should write, with the owner's three decisions recorded. No code changes.

```text
today      repos with tickets: a question-style record        watched repos: a separate file
           two writers, two readers; the merge guards read only the first

decided    one dedicated approval record for every pull request          (docket-q-88a102cd1dc3aebb)
           agents may merge in watched repos, only on an exact match at the exact version,
           and only after both guards pass the same tests                 (docket-q-cf8903288794d3be)
           the check that refuses approval-style questions stays, as a nudge, not as protection   (docket-q-0aaf023751e6a369)

one merge check, whichever guard asks
  the pull request is open; its live head equals the head in the owner's record; the merge command is pinned
  to that head; any error, ambiguity, missing tool or deferred merge is a refusal
```

Consequences written into the spec: each open pull request is approved once more at the switch; new approvals appear on the Pull requests tab and no longer on Answered, with no Reopen; old records stay readable as history and are not converted.

The report proposes three build slices: read the one record; switch Approve and both guards together; approve on the far machine. The first two are filed as Backlog tickets for the owner's decision; the third is the existing docket-4bo.12.

## Evidence

Nothing can be tried: this is a document.

- The current behaviour was checked in code (the two stores, the predicate, both guards read-only) before writing; two assumptions in the ticket were corrected (the guards are not independent: pi delegates to the same shell hook; the check tests that the URL is among the evidence, not that it is the subject).
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip.

**Not verified:**
- Nothing here changes what the guards allow today. docket-fq7 (pull request 148) and its two guard changes come first.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

One new document.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
