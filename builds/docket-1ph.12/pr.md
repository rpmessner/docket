## Summary

Tickets: docket-1ph.12
Design: docket-1ph.12 docket-q-f0fd27278cc8d041 f3d8741af2d94ae4c7929bf34b1e9032d86bfd51e6e8f71f4310bc3819214df7 Lead picture
Visual change: docket-1ph.12/one-picture: a Go approval card for a visual bug shows its defect picture in a 252 × 140 frame that opens the viewer
Visual change: docket-1ph.12/several-pictures: with several pictures, the first shows and "View all N pictures" opens the viewer at the rest

A ticket about something that looks wrong can now carry the defect's picture, and its Go approval card on the Review desk shows it, so you judge it without opening a file.

```diff
 filing
+  docket new … --picture REF [--picture REF …]    # ordered ## Pictures list before ## Notes
+  docket attach ID --picture REF
+  invalid explicit reference -> refused before saving
+  visual bug with no picture -> files, prints the repair command
 where pictures live (evidence::Source::for_repo, same as question evidence)
+  pr-assets mode: same-project URLs pinned to a full commit
+  local mode: git-ignored PNGs under the host checkout; never uploaded
+  paired window: asks the project host for the bytes; never reads its own disk
 Go approval card
+  lead picture 252 × 140 + "View all N pictures" -> existing viewer
+  path named only in the text -> "No picture attached. The ticket names a file. Attach it…"
+  visual bug with no picture   -> asks for one
   Approve and Keep in Backlog unchanged
```

Local mode for an unlinked project uses the `local_design_pictures` setting from docket-e7x.5 once that lands. No separate visibility lookup.

## Try it

After installing, file or update a visual bug with `docket attach ID --picture REF`. Use a pinned same-project URL, or a git-ignored checkout PNG in local mode, and repeat `--picture` for a second one. Open it under Review desk → Go approvals, click the lead picture, close the viewer, and open it again from "View all". On a paired tab, the picture loads from the host with no copy on the viewing machine.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 a31b55cc8126f0e2de2a06ec0b3d65e73ae6f2f0

Captured in a private headless Sway with a made-up "Harbour Reports" project: the 409 px Review desk sidebar in a 1198 dark window beside 658 light. The after run opened the viewer from both controls at both widths, and moved to the second picture.

- **Before:**
  - `docket new --picture` was unrecognized, and there was no `attach`.
  - A prose-only visual bug got no hint.
  - The card had no picture.
  - A paired snapshot couldn't return PNG bytes.
- **After:**
  - `filing_pictures` (4), `remote far_defect_picture` (1) and window `defect_pictures` (3) pass.
  - The host refuses a file named only in prose, and one removed from the list.
  - The gate passed at the head.
- **Extra states:** `path-only-after.png` (a path named only in the text) and `no-picture-after.png`.
- **Not verified:**
  - a physical second machine;
  - local mode on an unlinked project, until docket-e7x.5 merges.

## Merge Danger

**Door:** two-way

**Blast Radius:** go-approval-cards

The ticket body gains a `## Pictures` section that the CLI manages. Paired reads keep the 4,000,000-byte cap, and older snapshots stay readable (`image_version` is optional).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
