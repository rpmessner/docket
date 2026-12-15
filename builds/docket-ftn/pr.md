## Summary

Setting up docket on a machine is one command, run on that machine. Before, a new machine had no config, the only guided route was a script run from another machine through Herdr, and the owner ended up writing the config file by hand.

```text
docket repo add --owner        run inside a checkout
  no config          -> creates it, lists this checkout
  config exists      -> appends this checkout; other settings, comments and order kept
  already listed     -> "Already listed in …", file untouched (same inode and mtime)
  then runs the ticket check and reports; a failed check exits 2 but keeps the listing

docket / docket ui / docket coordinator with no config
  -> "No docket config at <path>. As the owner, run docket repo add --owner in a checkout on this machine."  exit 2
```

- It sits beside the existing `repo request`, `repo status` and `repo withdraw`: `request` asks an owner window, `add --owner` is the owner doing it directly. Same owner-flag rule as other owner commands.
- Needs no window, no Herdr and no other machine. No machine name is hard-wired anywhere.
- `setup/work-mac.sh` (373 lines, run from the other machine) is removed; the README setup section is rewritten around the local command.
- Help and the remote snapshot protocol still work without a config.

## Try it

On a machine with docket installed and no config, inside the ticket checkout:

```sh
docket repo add --owner
```

You should see `Added to` with the config path and `tickets valid`. Running it again says `Already listed in` and changes nothing. The report has a block that does the same in a throwaway home without touching your real config.

## Evidence

- **Before:** `docket repo add` was an unknown command; `docket coordinator` with no config exited 0 showing only an offline route.
  **After** (run by the coordinator in a throwaway home): bare `docket` prints the message above and exits 2; the first `repo add --owner` reports `"added":true` and a valid check; the second reports `"added":false`; the config holds exactly the one checkout.
- CLI tests: fresh setup; existing settings, comments and order kept; checkout already listed by a home-relative path; malformed config; refusal without the owner flag; outside a git checkout; a broken ticket (exit 2, listing kept); missing config.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- Not run on macOS; the config location comes from the platform crate and its tests pass on Linux only.
- `docket coordinator` and bare `docket` now exit 2 without a config where they used to exit 0. Scripts in the skills and dotfiles repos that run on a machine with no config would see that; on machines with a config nothing changes.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A new owner command, and an exit code change only where no config exists. The removed script was the documented way to check the far machine from this one; the remote window itself now shows that.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
