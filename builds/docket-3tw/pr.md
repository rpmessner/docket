## Summary

Tickets: docket-3tw

Design: docket-3tw docket-q-6da211668298f8fd ee9911ae16edf71819944b088c63e74b803d2230241969009d6e0798b616e4e5 Marked

In a project whose code repo is separate, design pictures stay on the machine: questions and pull requests name repo-relative files, docket reads them locally, and marks them so it is clear nothing was uploaded.

```diff
 evidence source (docket-core)
-  pictures: pr-assets URLs only
+  linked repo: repo-relative .png paths, opened beneath the ticket repo
+    refused: absolute, '..', backslash, scheme, whitespace, control characters
   unlinked repo: unchanged

 Pull requests card (linked repo)
+  "Design evidence ready · 2 local pictures"   [On this machine]
+  missing file → "Not ready · 1 local picture missing", Check again;
+                 Approve blocked, Send back available
 design question card: "View 8 local images" [On this machine]
 picture viewer: [On this machine] album · builds/photo-3/after.png, no download retry
```

Visual change: docket-3tw/pull-ready-dark-1198: ready local evidence on a pull request
Visual change: docket-3tw/pull-missing-dark-658: missing local picture blocks approval, 658 dark
Visual change: docket-3tw/pull-missing-light-1198: missing local picture blocks approval, 1198 light
Visual change: docket-3tw/design-card-dark-1198: design question with local images, 1198 dark
Visual change: docket-3tw/design-card-light-658: design question with local images, 658 light
Visual change: docket-3tw/viewer-dark-1198: viewer shows the local path, paired
Visual change: docket-3tw/viewer-light-658: viewer shows the local path, single

## Evidence

Captured: f6b8c4e641655e3f460219efac7112562e2883a9 da02f31d254e3bff409d1f3c735c86f5e92c3fc1

Made-up linked project `alpha` (code repo `./darkroom`, work branch `develop`); each Before is the same screen for an unlinked project.

- **Before:** linked projects could only show pictures uploaded to `pr-assets`.
- **After:** core path tests (escapes refused), window tests for loading, the viewer, a missing file blocking approval and Check again recovering. `scripts/gate.sh` passed at this head.
- The build stopped (model allowance) before its gate. The coordinator merged the tip and fixed a 6 px jump of Send back and Approve between checking and ready, a renamed test target, a lint error and a Mac-only test stub (/usr/bin/cat); see `report-r2.md`.
- **Not verified:** the Mac run and a real linked repo on work_mac.

## Merge Danger

**Door:** two-way

**Blast Radius:** evidence

Unlinked projects keep today's behaviour. Linked projects read only relative PNG paths confined beneath the ticket repo.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
