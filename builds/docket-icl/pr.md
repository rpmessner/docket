## Summary

Tickets: docket-icl

Design: docket-icl docket-q-3a04a7d50800b138 cf8b85970f6e691d7fbd7a972294f50b0c9689365e442c8179b66c51031e7f67 Picture list

Visual change: docket-icl/size658: narrow: a picture over the viewer limit gets its own row with a red cross, "Too large: 9,392,320 pixels. Limit: 9,000,000. The coordinator must replace it.", and no Retry.

Visual change: docket-icl/size1198: the same, wide split.

Visual change: docket-icl/retry658: narrow: a picture that failed to download gets a row with amber arrows, "Download failed." and Retry on that row.

Visual change: docket-icl/retry1198: the same, wide split, with the reason in a second column.

When a pull request's design picture cannot be checked, the card now says why, one row per picture, and offers Retry only where trying again can help. This builds your pick, "Picture list". You reported "the retry button does nothing" on pull request 199, where the picture was over the size limit and no retry could ever pass.

```diff
 checking a pull request's pictures
-  stop at the first picture that fails
-  "cannot load Before (built-before.png)" + Retry, whatever the cause
-  Retry re-reads every pull request
+  check every picture and keep each failure
+  must be replaced (too large, not an image, over the byte limit): red cross, the reason with its numbers, no Retry
+  can retry (download failed or timed out):                          amber arrows, Retry on that row
+  trying now:                                                        blue spinner, Retry disabled
+  Retry fetches only that picture; when the last failure clears, the normal checklist returns
```

When Send back was already available for the pull request, the message to the coordinator now carries the same reasons. When Send back is offered, and Approve, are unchanged.

## Try it

After this is installed there is nothing to try until a pull request has a picture that fails. The next time one does, the card names the picture and the reason; if it says "Download failed", Retry is on that row and shows "Retrying download…" while it works.

## Evidence

Captured: 648129aa4ec183250c38460087e1628f2d829632 91ca399510dbc4415eb4b41160a7c6a0d6e528fd

Offscreen renders of the whole window with a made-up pull request. "Before" is the same data on the code before this change (a Retry on every failure).

| Change | Before | After |
| --- | --- | --- |
| docket-icl/size658 | ![before](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/size658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/size658/built-after.png?raw=true) |
| docket-icl/size1198 | ![before](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/size1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/size1198/built-after.png?raw=true) |
| docket-icl/retry658 | ![before](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/retry658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/retry658/built-after.png?raw=true) |
| docket-icl/retry1198 | ![before](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/retry1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/748fcd361046a8a0d4f4df94fb7ddcf9a7a83ce0/docket-icl/retry1198/built-after.png?raw=true) |

- The per-picture states are a table (checking, replace, retry, trying, passed); tests cover two failures on one card with Retry on the download only, a retry that succeeds, a retry that fails again, and a late reply from an older attempt that cannot overwrite a newer state or enable a newer listing.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** the pictures show the whole window with one state each, not stacked cards; the two-failure, retrying and recovered states are covered by tests and not pictured. At the wide split the reason can wrap under the name when the pane is narrow.

**Not verified:** the pictures were rendered before the last merge of the integration branch (which changed only the `docket branch` command, nothing in the window) and not re-rendered. No real GitHub traffic and not tried in your real window. Checking every picture instead of stopping at the first can take longer when several time out. At the wide split a long pull request title is cut at the card's edge; that was already so and is not changed here.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The design checklist on pull request cards and rows.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
