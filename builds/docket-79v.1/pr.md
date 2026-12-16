## Summary

Tickets: docket-79v.1

Three changes to the ticket form, from the process check (question docket-q-b7a29bbe65677737).

```diff
 filing a ticket
-  every ticket needs seven headings
+  bug, chore: For you, How to check, Visual change; the other four optional
+  feature, task, epic, decision: all seven, as before
 ## Visual change
   No                      no design label; picked up directly
   Yes                     design label; a mockup round first
+  Specified               followed by your own words as quote lines; no design label; picked up directly
+    > Move it left.
+    > Keep the colour.
 Work approvals, Approve on a ticket that changed on disk and lost a heading
-  "Review" with no reason
+  the existing Not saved notice says the list was out of date and names the missing heading
 docket show ID --json
+  "visual": "no" | "yes" | "specified" | null,  "visual_quote": "..." | null
```

**Specified** is for a look you already described, like the divider. The quote is required, and the build reads it from the ticket. It is not an approval and proves nothing about who wrote it: the ticket still needs your go-ahead. The skills launcher and publish step will learn this answer next; until then such a ticket is filed but not launched.

A gap found in review and closed: once a ticket was approved, edits skipped the form checks, so the design label could be added to an approved Specified ticket. Now a ticket that ends up Specified must have a quote and no design label, before or after approval. Notes, parking and closing are never blocked, and old tickets are not re-checked.

## Try it

After this is installed, file a bug with only three headings; it is accepted. In Work approvals nothing looks different unless an Approve is refused, in which case the notice now says why.

## Evidence


Captured: c97e4ad283d778c0daca5cf33da11e0f904546dd e46a56d6d0909c3c82eb573c541147775155f0c9

No pictures: the only visible change is a sentence in an existing notice.

| Type | Three headings | All seven |
| --- | --- | --- |
| bug, chore | accepted | accepted |
| feature, task, epic, decision | refused, naming the four missing | accepted |

| Visual change | Without design label | With design label | Pickup once approved |
| --- | --- | --- | --- |
| No | accepted | refused | direct |
| Yes | refused | accepted | mockup round first |
| Specified with a quote | accepted | refused | direct |
| Specified without a quote | refused | refused | |

- **Before**, new tests on the unchanged code: a bug with three headings was refused for four more; the quoted answer was rejected; Approve on a ticket that had lost "How to check" on disk returned a bare Review; adding the design label to an approved Specified ticket succeeded. **After:** all pass.
- `docket ready --go --json`, `docket pull show` and `docket guard paths` are unchanged in shape.
- `scripts/gate.sh` exited 0.

**Not verified:** not tried in your real window. Nothing reads `visual` yet outside docket.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every `docket new` and `docket update` goes through these checks. Existing tickets stay valid; the risk is a filing wrongly refused, which says which heading it wants.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
