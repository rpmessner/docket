## Summary

Three labels that described the implementation now say something useful or nothing. From the outside design critique (points 10 and 12); each claim was re-checked against the current window first.

```diff
 Backlog row, ticket with no parked date
-  test-4 · Parked date unknown
+  test-4                                   (a row with a date still shows it)

 Timeline legend
-  Created · Last note · Idle · Last commit · Status since      (always all five)
+  only the marks drawn in the rows and date range on screen; zooming past a note removes its key

 Stalled ticket, in the window and in `docket stalled`
-  no build, open question, owner step, hold or pull request
+  Nothing is working on this
   ("blocked by X, which is stalled" and the unavailable-build explanations are unchanged)
```

The Backlog claim was only partly true: dated rows already showed their date; only undated rows carried the filler.

## Try it

After the coordinator installs this: open **Timeline** and check the legend lists only marks you can see; zoom in until a note mark leaves the range and its key goes too. A stalled ticket on the **Go** tab reads "Nothing is working on this".

## Evidence

- Rendered tests at 658 and 1198 failed on the old labels and pass on the new ones; the zoom case and the CLI text are covered.
- The stalled sentence is also the `why` text in `docket stalled --json` and `docket ui state`. No key or kind changed. The skills repo does not match on the old sentence (searched; its stopped-build check returns the same result with either wording).
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures:

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/77642892f28411dd999f0d59d8fa8c9eadbc281b/docket-9hn/before-watch-stalled-1198.png?raw=true) Stalled rows list what the ticket lacks | ![after](https://github.com/rpmessner/docket/blob/77642892f28411dd999f0d59d8fa8c9eadbc281b/docket-9hn/after-watch-stalled-1198.png?raw=true) "Nothing is working on this" |
| ![before](https://github.com/rpmessner/docket/blob/77642892f28411dd999f0d59d8fa8c9eadbc281b/docket-9hn/before-658-timeline.png?raw=true) five legend keys | ![after](https://github.com/rpmessner/docket/blob/77642892f28411dd999f0d59d8fa8c9eadbc281b/docket-9hn/after-658-timeline.png?raw=true) Created, Last note, Idle: the three that are drawn |
| ![before](https://github.com/rpmessner/docket/blob/77642892f28411dd999f0d59d8fa8c9eadbc281b/docket-9hn/before-watch-backlog-1198.png?raw=true) "Parked date unknown" | ![after](https://github.com/rpmessner/docket/blob/77642892f28411dd999f0d59d8fa8c9eadbc281b/docket-9hn/after-watch-backlog-1198.png?raw=true) the ID alone |

**Not verified:**
- A tool outside these repos that matches on the old stalled sentence would stop matching; none is known.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Wording only, plus one JSON text value.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
