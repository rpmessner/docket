## Summary

`docket --help` fits one screen and is grouped by what you are doing. Migration and repair commands move to their own help page. No command is removed or renamed and none behaves differently.

```text
docket --help            77 lines  ->  24 lines, six groups:
                         Read tickets · Change tickets · Questions and steps for the owner ·
                         Approval · Builds and capacity · Setup
docket help migration    new page: copy-records, go --migrate, ready --unmarked, park-unmarked,
                         check --clean-go, check --clean-closed
docket go --help         migration notes removed; says what removing approval does
docket triage --help     shows how to park one ticket
```

The critique counted 58 lines; that was the number of commands, the real output was 77.

## Try it

After the coordinator installs this, run `docket --help`: six short groups. Then `docket help migration`: the six upgrade and repair commands. Neither changes anything.

## Evidence

- **Before:** `docket --help` printed 77 lines with migration commands mixed in.
  **After:** 24 lines, 77 columns at most; output matches the fixture byte for byte.
- Every one of the 58 command paths still routes to the same job (table test), and each has both help routes tested.
- `docket --skill`, the guide agents read, is unchanged byte for byte. No caller in the skills or dotfiles repos parses the old help layout.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- The three ways to park (`triage park`, `park-unmarked`, `go --clear`) still exist; help now shows one of them for everyday use. Removing or renaming any is a separate decision.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Help text and usage hints only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
