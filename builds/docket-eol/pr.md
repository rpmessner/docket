## Summary

One guided script that sets up docket on the far machine `work_mac`, run from this machine, so the remote window has real repos and questions to show.

```text
setup/work-mac.sh        (runs here; every far action goes through hc exec --on work_mac)
  1. ask which checkouts on the Mac to list
       only existing Git checkouts with a docket.toml qualify
  2. show the Mac's docket config path and the lines to add; write only after "y"
       takes docket's config lock, refuses a config that changed meanwhile or is a symlink
       nothing to add -> no write
  3. check each listed repo, on the Mac and over the link
       PASS/FAIL work_mac: docket check
       PASS/FAIL work_mac: docket ready --go --json
       PASS/FAIL work_mac: docket question ls --json
```

It does not clone or onboard repos, install anything, or need credentials on the Mac. A second run with no changes only checks. README points at it.

## Try it

```sh
/home/rpmessner/dev/utils/docket-macsetup/setup/work-mac.sh
```

Enter `~/dev/utils/docket` and any other Mac checkouts you want listed, one per line, then a blank line. Review the additions and type `y`. You should finish with three PASS lines per repo. If Herdr reports `needs_login`, run `hc machine login work_mac` and retry.

## Evidence

- Two full runs against a scratch home with two scratch repos (one with spaces in its path): six PASS lines each; the second run left the config byte-identical (same hash, mode and modification time).
- Declined, locked and stale writes left the original config untouched; comments and multi-line settings survived an addition; a missing repo failed its checks with a non-zero exit.
- `bash -n` and ShellCheck pass; far commands use only tools stock on the Mac (Bash 3.2, Perl, shasum), read through Herdr.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator). No protected file changed.

**Not verified:** a real run against the Mac. Nothing was written there; that run is yours. With only the docket clone listed, its `docket check` may report the foreign ticket sk-s2q as unresolved until the skills checkout is listed too.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Adds a script and a README section. It changes a config file only on the far machine, only when run and confirmed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
