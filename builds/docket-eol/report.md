# docket-eol: ready for the owner to try

Commit `5a997d244a0680d655cd0994e0a8279e4462b28c` on `feat/docket-eol-mac-setup`. No push. `setup/work-mac.sh` is executable and linked from README.md. `setup/` separates the repeatable owner procedure from protected build scripts and internal docs. No Rust or ticket changes in this commit.

I chose a local wizard driving `hc exec --on work_mac`. The owner can see the prompts here and test the actual link in one run. No script install, terminal attachment or credentials on the Mac. The Mac runs each listing and this machine validates the JSON array and exit status. The wizard reads the existing config into a private temporary directory here, removes it on exit and only sends a proposed change after confirmation.

## Try it

From this machine, with the connected Herdr alias and the Mac CLI already installed:

```sh
/home/rpmessner/dev/utils/docket-macsetup/setup/work-mac.sh
```

1. Enter `~/dev/utils/docket`, then any other Mac checkout paths you want listed, one per line without quotes. Press Enter on a blank line. Only existing Git checkouts with `docket.toml` qualify. If Herdr reports `needs_login`, run `hc machine login work_mac` here and retry.
2. Review the Mac config path and additions. Type `y` to save. Enter alone declines. With no additions the wizard skips the write. Press Enter to check.
3. Expect these lines for each repo. Empty arrays pass.

```text
PASS work_mac: docket check
PASS work_mac: docket ready --go --json
PASS work_mac: docket question ls --json
```

Run again and press Enter twice to check without changes. **Owner acceptance pending:** I did not run the wizard or write anything on the Mac. With only the docket clone, `docket check` may still fail on `sk-s2q` (docket-4bo.5). Listing the checkout that supplies that ticket requires the owner's decision and an existing clone. The wizard does not clone or onboard repos. No browser, preview unit, database or video applies.

## Verification

- `bash -n setup/work-mac.sh`, `mise x shellcheck@0.11.0 -- shellcheck setup/work-mac.sh`, `git diff --check` and main-checkout `docket check` passed. Existing warnings: two stale Go marks and deprecated coordinators. Pre-commit hook passed.
- `evidence/first.txt` and `evidence/second.txt` are full PTY runs. A local hc adapter replaced only the remote target with real local `hc exec` and explicit environment/working directory. Scratch paths: `/tmp/docket-eol-test/home`, `/tmp/docket-eol-test/config`, `/tmp/docket-eol-test/data`, `/tmp/docket-eol-test/state`. Two scratch Git repos, one with spaces. Six PASS lines per run. Both reported `Added` via `docket repo status --json`. The isolated PATH excludes hc inside docket, so ready warned about build liveness and returned a valid list. This did not test SSH.
- `evidence/after-first.txt` and `evidence/after-second.txt` match byte for byte: same config inode, mtime, mode 600 and SHA-256. `evidence/risk.txt` records six additional checks.
- Read-only version probes through Herdr: Mac `/bin/bash` 3.2.57, `/usr/bin/perl` 5.34.1, shasum and Digest::SHA 6.02, File::Path 2.18, File::Temp and Fcntl available. Far commands use stock Bash tests, cd/pwd, cat, shasum and Perl, no GNU flags. Python 3.11+ and the interactive Bash script run here only.

## Review against 1904e49e6443b505d673bfee2fac018b889a998f

### Standards

Ready. The three stages use the wizard template, with ShellCheck metadata for the template's literal bracket and unused helpers. No library logic changed. Browser banner and clearing finish omitted so checks stay visible. No protected files or private Mac details. No open findings.

### Spec

Ready for owner run. Fixed noisy Python errors on missing replies before commit. All three checks run even after a failed check and failures produce nonzero exit. No automatic onboarding. Declined to judge real Mac acceptance, reserved for the owner.

### Risk

Ready. Fixed stale-write risk before commit by taking docket's `config.lock`, comparing the digest under lock and publishing a same-directory temp file. Level 4 proof: `risk.txt` confirms declined, locked and stale writes left original bytes intact, multiline settings and comments survived an addition, duplicate input did not rewrite, and a missing repo failed all checks. Symlink configs are refused. As with docket, avoid simultaneous manual edits outside the lock. No open Critical or Important findings.

## Final gate

`RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 twice. Scratch terminals `t1gh` and `t1gn` both exited on their own. No live tests or windows left. Final run (`t1gn`) ended with:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s
text guard ok (447 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 1.259s

OK
```
