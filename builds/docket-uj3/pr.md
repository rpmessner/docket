## Summary

Slice 1 of the single approval record: docket can now read and judge one approval record per pull request and version, in both stores. **Nothing is switched.** Approve writes what it wrote before, both merge guards read what they read before, and the new verdict authorizes nothing yet. Nothing in the window changes.

```text
where a record lives (read only in this slice)
  tracked repo      <git common dir>/docket/approvals/OWNER/REPO/N/HEAD.json     shared by worktrees, never committed
  watch-only repo   <docket data folder>/approvals/OWNER/REPO/N/HEAD.json

validate(pull url, live head, bytes) -> one named verdict
  owner_approved   exactly: version 1, this URL, this head, by owner, from the window, a real timestamp
  missing          no record for the live head (a question-only or old-style approval is "missing")
  stale            record is for another head            (older heads are history, never candidates)
  malformed / unsupported_version / wrong_pull / not_owner / not_window
  ambiguous        two checkouts or two fetch URLs claim the repo, or conflicting files
  unavailable      the live head could not be read       closed / unconfigured

docket pull show <url> --json
  existing keys unchanged ("approved", "approval_store")
+ "verdict": { "version", "pull", "head", "approved", "reason" }      a preview; it does not authorize a merge
```

Any unexpected file, link or redirected folder under a pull request's record folder refuses the whole pull request. You accepted protecting both folders (docket-q-eb159f21be0f3571); the guard changes are filed in dotfiles (dot-ue4) and skills (sk-gu6) for your Go there.

## Evidence

Nothing to try by hand; no real approval was written and no merge command was run.

- **Before:** no reader for the new record; `pull show` had no verdict.
  **After:** each refusal above is a named test at the validator, and the real binary is run against scratch repos with a stand-in `gh` for both stores (10 CLI and 6 core tests): linked worktree, symlink, overlapping checkouts, question-only, conflicting claims, merged, stale, wrong URL, invalid head, failed lookup.
- A false positive found in review and fixed: an origin with two fetch URLs is now `ambiguous`.
- Existing approval questions replay byte for byte; the current approval check against both live guards still reports `441 file sets, 136 command checks, 0 discrepancies`.
- Gate: `scripts/gate.sh` exits 0 at this head, which contains the current integration tip.

**Not verified:**
- No live GitHub request was made in tests; the head read is a snapshot, so the eventual guard must still pin the version on the server side, as merges do today.
- "by owner" and "from the window" are statements in the file, not signatures: the protection is the folder guard, which is not merged yet. That is why nothing reads this verdict for authorization in this slice.
- The comparison against the two guards covers today's question-based check only; comparing the new reader across guards belongs to the cutover slice.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One added key in `pull show --json` and a new read path nothing depends on yet.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
