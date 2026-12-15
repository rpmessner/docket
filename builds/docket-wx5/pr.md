## Summary

Tickets: docket-wx5

Pictures on question and pull request cards load several at a time and are remembered, so a card you have seen appears at once. You reported they "load in really slowly"; they were being fetched from GitHub one at a time and forgotten after an hour.

```diff
 pictures on a question or pull request card
-  fetched one after another (one `gh` call each)
+  six at a time; the one you clicked first, then those in view, then the rest
-  saved copy thrown away after an hour
+  kept for good when the address is pinned to a commit (folder capped at 500 MB, oldest removed first)
-  switching to another question and back starts over
+  loaded pictures stay in memory (up to 64 pictures or 128 MB, least recently used dropped)
+  when the picture's commit is in a local checkout of that project, it is read from git on disk, no network
 loading and failed states, the one-origin rule, size limits, "every option must load before you pick"     unchanged
```

## Try it

After this is installed: open a design question with many pictures you have not opened today; they fill in within a second or two. Switch to another question and back, or restart docket and reopen it: they are there at once.

## Evidence

Measured with a fake `gh` that takes 0.4 s per call, 16 pinned pictures, until all are decoded:

| | First open | Calls | Reopen after the old one-hour limit |
| --- | ---: | ---: | --- |
| Before | 6.5 s | 16 | fetched again (16 calls) |
| After | 1.2 s | 16 | 0.5 ms, 0 calls |

- Reopening a question with the disk cache moved away and `gh` disabled still shows every picture (kept in memory).
- A local checkout serves only the exact committed file at that commit and path; a missing commit, a different path or another repository falls back to GitHub. Never a working-tree file.
- The pick rule holds with concurrent loads and one failed picture.
- `scripts/gate.sh` exits 0 at this head.

**Not verified:** timings are from the fake, not live GitHub or a real window. The "Before" reopen figure is the old behaviour after the hour had passed; an immediate reopen was already quick.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Picture loading for question and pull request cards. The cache folder can now grow to 500 MB.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
