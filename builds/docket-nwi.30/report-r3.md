# docket-nwi.30: Gate after PR #506

Merged main at `a515236565aa4e19d0a5eee2fd3be231c02a3e42` into the reviewed branch. Merge commit: `facec7d8db89539b32c62d84b88447083ec873be`. The cached `origin/main` already matched the requested tip, so no fetch was needed. The merge had no conflicts and needed no manual edits. The changes specific to this ticket are identical to the accepted round 2 diff. Main already contains the #485 dependency.

## Evidence

All nine focused slot tests passed in `t6cs`, including unchanged-input reuse, input changes, expiry for guaranteed and lent grants, and capacity timestamps on cache hits.

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-cli --bin docket slots::
```

The first full gate (`t6cv`) passed formatting and Clippy but failed during the window suite when Git and GPUI could not spawn with `EAGAIN`. See `gate-fail-3.log`. The coordinator confirmed host task exhaustion and cleared the retry. The identical gate passed on the unchanged head in `t6fb`:

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.30 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.30: ok
gates fix/docket-nwi.30-rank-unchanged: ok
```

`gates.json` records one command, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit `0`, base `a5152365`, and passing HEAD `facec7d8db89539b32c62d84b88447083ec873be`. `docket check` returned `valid: true` with no errors. The worktree is clean.

## Review notes

- **Standards.** Reviewed the diff from the brief base `40833877`, separating upstream changes from the ticket diff against `a5152365`. The merge introduces no new ticket code, and `git diff --check` and the full gate pass. No open findings.
- **Spec.** The focused tests pass on the merged tree. The private idle probe was not repeated in this gate-only round. `report-r2.md` records eight idle polls without a rank recomputation or ticket-file open. No open findings.
- **Risk.** The round added no cache, locking, persistence, or public interface changes. The accepted cache checks remain intact, and the full gate passed after the host task limit recovered. No open findings.

No build work remains. No preview or Pi test sessions were started. Nothing was pushed.
