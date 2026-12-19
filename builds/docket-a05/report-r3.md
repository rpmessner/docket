# docket-a05 report (round 3): partial

Status: **partial**. Done: CLI probe bound with test and timings, merge of the integration tip, locked gate at HEAD 8e539ddf. Not done: sway captures, manifest.json, ux-critique, live relaunch verification (item 3).

## Summary
- Item 2 (probe bound): the CLI's revision probe reads with a 100 ms cap and is skipped when no window socket exists. Any probe error means no warning.
- Merged origin/feat/docket-dnc.37.3-split-desk into the branch (merge 605fef4c) at integration tip 5cf1ebd3 (#392).
- Final gate passes at HEAD 8e539ddf.

## Evidence
- Commits: dc7b99b1 (bound the probe), e9f0e2ce (test), aa340a08 and 8e539ddf (formatting and test lint).
- New test `crates/docket-cli/tests/revision_probe.rs`: a socket that accepts and never answers; `docket ready` finishes under 1000 ms. Passes.
- Timing (5 runs each, `docket ready`, wall clock, debug build, this machine):
  - no window socket: 153–187 ms (median ~155 ms)
  - silent window (accepts, never answers): 257–275 ms (median ~258 ms)
  - added time with a silent window: ~100 ms per command (the probe cap). Without a window the probe adds nothing measurable.
- Gate: `closeout.py gate docket-a05 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `check_gate ok`, `gates feat/docket-a05-revision-marker ok`, exit 0, at HEAD 8e539ddf.

## Not done
1. **Pictures (item 1)**: no headless-sway whole-window captures. Not taken: CLI newer, window newer, unknown, different revisions, relaunch failed. No before (integration tip) or after (head) captures. `evidence/manifest.json` not written. No ux-critique run.
   - Note on the brief: "1198 dark and 658 light" conflicts with the approved change names (`*-658` and `*-1198`, dark). Captures would follow the names and approved pictures (dark) unless told otherwise.
2. **Live relaunch (item 3)**: not verified. Nothing started in sway, no receipt bump, no `docket ui state` check. Relaunch uses `docket` on PATH for the `--version` check and for `docket ui`. The brief asked for resolution like the CLI's own resolution; that is not implemented, and the report cannot name the binary path used.
3. **Code review**: no written three-axis review in this round; the open risk is the extra probe per command (bounded now, 100 ms).

## Try it
- Not started. No preview, no walkthrough; browser checks are out of scope for this build.

## Review notes
- Standards: clippy clean across wire, platform, cli, window; the probe-test lint rules followed.
- Spec: dot and card follow round 2; the captures and live relaunch above are unverified.
- Risk: probe adds up to 100 ms to each command with a silent window; no change in exit codes or stdout.
