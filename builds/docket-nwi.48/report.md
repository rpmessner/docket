## Summary

```text
ready --go
  current declaration              → no warning
  same problem stamped today      → no warning
  new problem or new local day    → save today's stamp and warn
  stamp unavailable               → warn without failing the command
```

The warning text, required version, and declaration format stay the same.

## Evidence

- **Before:** The CLI tests failed because an old marker suppressed the first warning, the warning stayed silent on the next day, and a directory where the stamp should be suppressed the warning. The declaration test failed when a new behind version reused the missing-version stamp.
- **After:** `cargo test -p docket-cli --no-default-features --locked --bin docket --test contract` passed all 28 tests. Eight concurrent `ready --go` calls across two repos printed one warning per consumer and kept stdout valid JSON. With the stamp directory read-only, both warnings still printed on both calls the next local day. No preview was needed for this CLI-only change.
- The post-commit gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed. `closeout.py gate` printed `gates fix/docket-nwi.48-warn-daily: ok` and recorded exit `0` for `43a6102f9652b8acd1fa9c96f71588a43160f0a1` in `gates.json`.

## Merge Danger

**Door:** Two-way. Reverting restores the old marker behavior. No ticket records or declarations migrate.

**Blast Radius:** CLI. The only new persistence is a warning date under Docket's per-user data folder.

## Review notes

- **Standards:** The second gate caught a disallowed `fs::write` in a fixture. `43a6102f` replaces it and the other new fixture write with approved writers. The final gate passed. No open findings.
- **Spec:** Reviewed against brief base `789724f366defaddba99ff5bf38ef57c21681bc4`. The key separates consumers, required versions, and declared problems. Version 1 has no positive behind declaration, so the declaration test uses a synthetic requirement of 3 and exercises the same production warning function. The shipped version and CLI trigger stay unchanged. No open findings.
- **Risk:** The lock spans the stamp read and atomic write. The concurrent and read-only CLI probes verified suppression and fallback. Empty legacy markers refresh on first use. A first gate timed out before acquiring a machine slot; the passing gate used a longer closeout timeout and the exact same gate command. Its receipt recorded the then-current tracking base `03b2287146e21dcca586da861c2ffe0367a9da0c`; the branch was not rebased.
- Commits: `af01d8094a42fcca1a04e5fd3dbb1dde81e76564`, `43a6102f9652b8acd1fa9c96f71588a43160f0a1`. No child agent sessions. Scratch command terminals: `t6xh`, `t6xk`, `t6xm`, `t6xq`, `t6xr`, `t6xt`, `t6xw`, `t6xz`, `t6zq`, `t6zv`, `t6zw`; all exited.
