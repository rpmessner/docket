## Summary

Closes the original docket epic (`docket-dnc`: the Rust ticket tracker, questions and native window), as you chose in docket-q-cc5b94753ec8f575. All 45 of its child tickets are closed. Documentation only: no code changes.

```diff
 README.md
   ### Ask the owner to do something
+  ### Ask the owner to pick a design      (new: the design question kind merged in pull request 170)
   ### Hold approved work
 tickets/docket-dnc.md
-  status: deferred
+  status: closed
```

I checked the README against what the epic delivered before closing it. Setup, the window, merge approval, keeping work moving and configuration were already current; the one thing a reader could not find was how to file a design question, so that section is the addition.

## Evidence

Nothing to try: text only.

- `docket check` is valid after the close.
- The new section's command matches `docket question new --help` in the installed build (`--kind design`, `--design-options`, `--supersedes`).

**Not verified:** the full gate was not rerun for a text-only change to `README.md` and one ticket file.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

🤖 Generated with [Claude Code](https://claude.com/claude-code)
