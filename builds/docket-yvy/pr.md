## Summary

Work approval slice 2, the part you asked for directly: an incomplete ticket is refused at the command, so the agent has to call again with the six parts filled in before you ever see it. And no route can give Go to a ticket that is missing parts.

```diff
 docket new "Tidy the cache" --type chore
-  filed; under an approved epic it even inherited Go
+  refused, nothing written:
+    Missing: ## For you, ## Why now, ## Touches, ## Leaves alone, ## How to check, ## Risk or cost, ## Visual change
+    (followed by how to supply them; `docket new --help` shows a complete example)

 docket update / reopen that would leave a waiting ticket incomplete
-  accepted
+  refused the same way

 Go on an incomplete ticket (your Approve, "Approve all", Backlog bring-back, the command line)
-  granted
+  refused; a batch with one incomplete or changed ticket grants none of them

 tickets that already have Go, or inherit it      unchanged
 old incomplete tickets                           still listed, `docket check` names their gaps, cannot be approved until fixed
```

## Try it

After this is installed, on Work approvals click Approve on an older ticket that lacks the six parts. You should see a line such as `Not saved. docket-xyz: Missing: ## Touches. Try again.` and no approval. A ticket filed with all six parts approves as before.

That message is all today's card shows. The card that displays the six answers and marks what is missing before you click is the next slice (docket-q90, layout "B: highlighted scope", which you already picked). Until it lands, "Approve all" refuses the whole selection if any ticket in it is incomplete, instead of skipping it.

## Evidence

- **Before:** the old command accepted a title-only chore under an approved epic (exit 0, inherited Go).
  **After:** five command-line cases in scratch repos compare the refusal text with the spec exactly, confirm nothing was written, and retry successfully using only what the error says.
- Go: every grant route is tested against a complete ticket, an incomplete one, a ticket edited between review and click, and a mixed batch; existing and inherited marks survive.
- The rendered Work approvals test covers a refused click, repair, approve and Undo.
- The build's own review found and fixed one real hole: parking an old incomplete ticket was wrongly demanding repairs.
- `scripts/gate.sh` exits 0 at this head (on top of 179).

**Not verified / limits:**
- A text editor that ignores docket's lock can still save an incomplete ticket file by hand; `docket check` reports it and it cannot receive Go.
- Other repos' agents file tickets with the same command and will start being refused until they supply the six parts. The error tells them how; the matching instruction for the skills repo is routed to its coordinator.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every agent in every repo that files or edits docket tickets, and every Go click. Nothing already approved changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
