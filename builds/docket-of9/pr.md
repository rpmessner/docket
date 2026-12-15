## Summary

Approve now writes one record per pull request and version, and only that record can say "the owner approved this". This is docket's half of the switch you chose (one approval record for the window, the dotfiles guard and the skills guard); dotfiles pull request 87 and skills pull request 83 are the other two halves.

**Do not expect this to be installed when it merges.** The three merge first, under today's checks; then merges pause everywhere while docket is installed and both guards are switched on together; a comparison run must show zero mismatches before merges resume.

```diff
 you press Approve on a pull request
-  window answers a hidden "confirm" question (pull URL, head in its history)
-  coordinator notice: "[docket question <id>] answered accept"
+  window writes approvals/OWNER/REPO/N/HEAD.json once (two clicks at once still write one)
+  coordinator notice names the pull request URL
+  nothing new appears under Answered            (your decision docket-q-99f1a8141e5d3755)

 docket pull show URL --json                      (what both guards will read)
-  nested fields from earlier slices
+  exactly {version, pull, head, approved, reason}; approved is true only for an open pull request
+  whose live head has your record. Anything else refuses.
```

Unchanged: the pull request card and its "Approved on Local" line, Send back, questions of every other kind, and every approval you have already given (old records read byte for byte the same; they just no longer count for a pull request that is still open after the switch, which asks again).

## Evidence

Nothing to try by hand before the coordinated install: testing with the real approval store is exactly what must not happen. What you will see afterwards is below (made-up data, offscreen).

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/before-approved-658.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/after-approved-658.png?raw=true) |
| Approved card: identical | |
| ![before](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/before-answered-658.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/after-answered-658.png?raw=true) |
| Answered counted the approval | Answered no longer gains an entry |
| ![before](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/before-approved-1198.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/after-approved-1198.png?raw=true) |
| ![before](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/before-answered-1198.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3a70be69b3b72193b12ca5a706a39e632368239b/docket-of9/after-answered-1198.png?raw=true) |

- **Comparison against the two new guards as staged** (dotfiles d786e14, skills c420821): all three check paths read the new record; 12 record cases, 441 question file sets and 137 command checks, 0 discrepancies. Covers wrong URL, wrong head, missing, wrong role, unknown version, merged, a failing `gh` with empty output, duplicate and missing pins.
- **Against today's guards:** correctly reported as "not switched", and they keep deciding exactly as now (0 discrepancies).
- **Old approvals still read the same:** the installed docket and this build print identical bytes for the same approval question.
- Named tests: two clicks at once publish one record; an old open pull request asks again; approving creates no Answered card; nothing is written into a watched checkout; Send back unaffected.
- `scripts/gate.sh` exits 0 at this head.

**Not verified:**
- No real merge and no real approval were made. The last line of defence against a push racing the merge is GitHub refusing a pinned merge; that is relied on, not tested here.
- The skills close-out script's own check is verified by the skills side, not by this comparison.
- Viewing another machine's approvals (far, read-only) still reads the old history; follow-up before far approvals are enabled.
- The pause during install is something the three coordinators do, not something software enforces.

## Merge Danger

**Door:** one-way in practice: after install, new approvals exist only as records the old guards cannot read, and this build's `pull show --json` is deliberately incompatible with the old shape. Rolling back means restoring docket, dotfiles and skills together under a merge pause.

**Blast Radius:** large

Every agent merge in every repo that uses docket's Approve goes through this. If it is wrong the expected failure is refusal (nothing can merge), not a wrong merge.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
