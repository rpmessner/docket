## Summary

Tickets: docket-p9m.22
Design: docket-p9m.22 docket-q-04b6773ee365183b 2391e734dfbf59bf4e00e735b7e7854673a56929d28107d1d546499b5ff69230 Separate groups
Visual change: docket-p9m.22/list-1198-dark: Pull requests counts every open pull and lists the ones docket can't approve in two groups below the waiting rows, at 1198 dark
Visual change: docket-p9m.22/list-658-light: the same at 658 light

Review desk → Pull requests used to list only pull requests docket can approve. An open pull request on another branch, or one docket didn't open, didn't appear at all. Now every open pull request shows, with what you can do about it.

```diff
 <Pull requests>
-  header: "Pull requests"
+  header: "N waiting · M open on GitHub"      # stays put while the list scrolls
   waiting rows (unchanged; Approve stays in the reader)
+  Other target branches (n)     off-target, stacked, release
+  Managed on GitHub (n)         not opened by docket, approved and waiting for merge, sent back
+    card: #, title, head → actual target, reason, [Open on GitHub ↗]   # no Approve, no Record
```

The Needs you count, the general decision list and the approval rules are unchanged.

## Try it

After installing, pick a project with an open pull request docket didn't open, or one on another branch. In Review desk, switch the queue to Pull requests. The header counts it, its card names the real target and the reason, and Open on GitHub opens that pull request. Opening a waiting row still shows Approve in its reader.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c d34b0ce91509d25efae5523aff7682805a53467f

Captured in a private headless Sway, with the design round's made-up "atlas" pull requests and no owner window or real repository. The Before uses the window sources at `7db0b7b1`; main's later changes didn't touch the window or its dependencies.

- **Before:** the screen listed only the two waiting pull requests.
- **After:** the route tests failed first (`missing Other target branches (1)`, then `missing 2 waiting · 4 open on GitHub`), and now pass:
  - both GitHub button destinations;
  - Approve in the waiting pull request's reader;
  - the count staying visible with the groups below the fold;
  - the other states.
- **Tests and gate:** the 26 `needs_you` tests and the forge boundary test pass. The gate passed at the head.
- **Extra states:**
  - `after-states.png`: stacked, release, approved and sent-back pull requests together.
  - `after-long.png`: `38 waiting · 40 open on GitHub` with neither group in view yet.
- **Not verified:**
  - a live project's pull requests;
  - macOS;
  - the system browser opening (the tests check the link reaches the app's external-link seam).

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-requests-screen

Presentation only: no change to forge fetching, approvals or merge policy. The existing limit of 1,000 open pull requests per project applies, and the header counts what loaded.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
