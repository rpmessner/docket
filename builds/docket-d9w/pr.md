## Summary

Tickets: docket-d9w
Design: docket-d9w docket-q-0921b3b7952c1a92 730b281b40fc8420c9dd22c83116ebcca604829655ba2da2f0e1dc3d90f9d305 Needs you
Visual change: docket-d9w/wide-dark: one Needs you tab replaces the six local decision tabs; Open lists pull requests, questions, steps and Go approvals by kind, with mail under To read (wide, dark).
Visual change: docket-d9w/compact-light: the same at compact width, light; project and date sit under each title.
Visual change: docket-d9w/done-dark: the Done filter holds answered questions, finished steps and approved or held work (dark).

```diff
 decisions pane, local project
-  Inbox · Questions · Your steps · Pull requests · Work approvals · Answered
+  Needs you 7 •
+    Open · Done · Saved · Dismissed      By kind · By age
+    All kinds · Pull requests · Questions · Your steps · Go approvals · To read
   Results   (unchanged; shows only while a review waits)
```

The count is decisions only (pull requests, questions, steps, Go); unread mail is the dot. Selecting a row opens its reader in place, and Back to list keeps the filter and scroll. Every old action is still reachable: bulk Go, special question and pull request states, finished-step details and searchable question history sit behind the kind filters.

**Differs from the pictures:** the pictures gave the ledger the whole window; here it stays in the existing right-hand decision pane, so the filters wrap to more lines and long titles can take two lines. The window's split is unchanged.

Withdrawn questions (#448) and map work (#447) are now carried in: Withdrawn is under Done → Questions → Browse question history, and map work shows a **Map** mark in Go approvals. Review counting (2tn) hasn't landed yet.

## Evidence

Made-up data, native window in headless Sway; before is the integration tip's six tabs.

Captured: 88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d 55ff48c85722127360fe872e76dc3f933a1811fd

- **Before:** the three rendered-state tests failed on the tip: there was no Needs you tab.
  **After:** eight new rendered tests pass, covering the pictured states, age order, returning to a filtered list, approving a pull request at its current head, and Go and step writes going to the selected project under All projects. The old tab tests were rewritten to the new paths; none was dropped.
- Gates exit 0 at 55ff48c8 on base 88e64ddc: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, the diff check, and the Needs you capture tests.

## Merge Danger

**Door:** two-way

**Blast Radius:** decisions pane

The biggest change in this batch: every owner decision now goes through one tab. Remote and watched projects' presentation is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
