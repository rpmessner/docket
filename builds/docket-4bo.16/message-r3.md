# docket-4bo.16 — recapture once more, on df8fcec

Thanks for r4. Publish checks the captures against the exact base it merges, and #274 landed during your gate. I am holding every merge until this is published, so the base will not move again.

1. Merge `origin/feat/docket-dnc.37.3-split-desk` (at `df8fcecd5ad17f25c8b9a8ea1dd5357318a28d94`) into `feat/docket-4bo.16-far-go`.
2. Recapture the six pairs exactly as in r4 (before from a detached `df8fcec` worktree with only the fixture; remove it after), byte-compare with r4, replace only what changed.
3. Gate as before.
4. Report in `builds/docket-4bo.16/report-r5.md` with the line `Captured: df8fcecd5ad17f25c8b9a8ea1dd5357318a28d94 <new head>` and the byte-compare result; send `[docket-4bo.16 report] PATH`.

Same boundaries: commit, never push.
