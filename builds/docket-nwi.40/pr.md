## Summary

Tickets: docket-nwi.40
Design: None: nothing a user sees changes.

Abandoning a build now goes through an ordinary docket confirmation, "Abandon this build?", which the owner accepts with the existing Accept button. A typed record binds it to that exact build, so a runner can trust it. Docket itself never retires a build.

```diff
+docket instruction abandon <ticket> --reason '…'   # files the confirmation; one open per build
+docket instruction list [<ticket>] --json          # pending | stale | handled
+docket instruction outcome <question-id> --acceptance <rev> --detail '…'   # exactly one outcome
 .git/docket/questions/<question-id>.abandonment.json   # protected sidecar, under the question lock
   binds: question id, created, ticket, displayed ask
   build: numbered brief path + effective terminal
```

These don't authorize a retirement:
- a written "yes";
- an open question;
- an ordinary confirmation without the sidecar;
- the old after-the-fact receipt.

Reopening the question revokes its acceptance. The question's Markdown and JSON are unchanged.

## Evidence

- **Before:** the test-first runs failed on the missing recording and outcome, duplicate creation, stale projection and direct-CLI acceptance.
- **After:** the 11 instruction tests pass, none ignored. They cover:
  - a missing build, and a non-owner;
  - the displayed-card requirement;
  - refusing a written "yes";
  - a duplicate, and a replacement that reuses its branch and terminal;
  - a restart, a reopen, and a single outcome.
- **Older readers:** a CLI built at 55b1b39a reads the question with the sidecar present, and its `question ls --json` bytes match the new CLI's.
- **Gates:** the workspace gate, that compatibility test and the merge verifier (against both guard implementations) all pass at the head.
- **Not verified:**
  - the runner's actual retirement, just-in-time recheck and races; that's the skills follow-up;
  - a live cross-machine sync.

## Merge Danger

**Door:** two-way

**Blast Radius:** questions

A new sidecar file next to protected questions; older readers ignore it. The runner half (`instruct.py`, `go-state.py`) ships separately in skills.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
