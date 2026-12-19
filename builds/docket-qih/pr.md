## Summary

Tickets: docket-qih
Design: None: nothing a user sees changes.

Today, when a design picture on a pr-assets pull request card fails in a way you can't fix, the card disables both Approve and Send back: you're left with nothing to do but open the chat. The download fails, or the picture is too large, can't be decoded or isn't a GitHub picture. Now Send back stays available, so the coordinator is asked to fix it. Pictures still loading or being retried keep waiting as before.

```diff
 pulls::decision, design picture blockers
-  local source only: Missing | Replace          -> MissingEvidence (Approve off, Send back on)
+  any source:        Missing | Replace | Retry  -> MissingEvidence (Approve off, Send back on)
   Trying | Checking | Setup                     -> Checking (Loading…, no Send back)
```

`Retry` is the failed-download state that waits for a "Retry picture" click. `Trying` is a retry in progress, and it still waits. Local cards are unchanged: `Retry` never occurs locally, and `Missing` never occurs on pr-assets.

## Evidence

- `owner_unfixable_picture_offers_send_back`: a pr-assets card with an "Outside the picture viewer" picture has Approve disabled and Send back enabled, and Send back records a fix request. It failed before the change and passes now.
- `picture_still_loading_has_no_send_back`: a card with a picture still loading keeps "Loading…" and offers no Send back.
- `marked_pull::picture_reasons`: the download-failure and "Too large" cases now offer Send back. This was the one assertion that encoded the old behaviour.
- `cargo test -p docket-window --lib`: 816 passed. The full gate is recorded with closeout at 065cf401.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull request cards

More failed pictures now offer Send back, never Approve. When a card mixes a failed picture with one still loading, Send back is offered, because the failed one needs fixing either way. Machine setup failures, such as an unavailable cache, still wait.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
