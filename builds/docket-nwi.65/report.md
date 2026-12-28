# docket-nwi.65: what held full build slots

Added `notes/2026-12-27-research-slot-capacity-holders.md` in commit `4d092bf303e471df6c6ce690a2d42ee7fe94ae58`. It breaks down all six first-week tails by configured total and holder kind. No product code, settings, limits, or slot records changed.

## Findings

- Working turns held 81.76%–100% of occupied slot-seconds in every cohort and total previously attributed to full capacity. Across those rows they held 6,009,496 of 6,143,959 occupied slot-seconds (97.81%). The remaining time was mostly legacy grants without a redemption marker (1.84%), unknown state (0.23%), and coordinator self-builds (0.11%). Grants with an ID but no recorded redemption held 317 slot-seconds.
- The additional intervals that were physically full but carried a different exclusion account for 2,160 job-seconds. Working turns held 69.57% of occupied slot-seconds there. This does not make capacity the sole reason for those waits.
- Before the journal, lifecycle replay supports saturation for 111,809 job-seconds at the last grant's logged total. Working turns account for 96.37% of that estimated occupied time. This estimate cannot rule out settings changes between grants.
- No slot-seconds were classified as launching or starting in the measured intervals. Legacy grants could hide launch delay. The note keeps them separate from identifiable grants with no recorded redemption and does not claim exact holder state between reads.

## Recommendation and follow-ups

1. Trial staggering approval batches and non-urgent finishing requests on comparable busy days. Keep the total, rank tiers, and urgent finishing policy unchanged. Compare the same slot-wait p90s, waits still open at cutoff, time full by total, and completed jobs. Include time from readiness to grant so the trial cannot appear to improve waits by moving delay ahead of approval or the finishing request.
2. Keep the separate investigation of unused grants. The measured holder shares do not support prioritizing a reservation-path change ahead of sustained working-turn saturation.
3. For the next measurement, consider recording holder kind at the same read as occupancy and reporting missing coverage. That would remove the same-second join ambiguity and help distinguish grants from reservations without relying on lifecycle timing.

## Evidence

- Copied the prior private snapshots to `/var/tmp/docket-nwi.65-capacity-holders/`. `cmp` matched the wait snapshot and all seven journal files byte for byte with the docket-nwi.63 copies; the wait digest also matches docket-nwi.22.
- Ran `python3 verify-note.py <note>` from that scratch directory. It extracted and ran the committed note's Python replay in both modes. It reconciled 80,895 non-overlapping full intervals with the 25 published rows and the exact-p90 results. The replay also checked the earlier study's full job-seconds for each of the six cohorts, separately from additional full intervals with different exclusions.
- `docket check` in the main checkout returned `valid: true` and zero errors, with existing ticket-state warnings. The commit hook's check also passed. `git diff --check` against the brief base passed. The branch is clean.

## Final gate

From the main checkout:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.65 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exact recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Passing HEAD: `4d092bf303e471df6c6ce690a2d42ee7fe94ae58`. Receipt: `~/dev/utils/docket/builds/docket-nwi.65/gates.json`.

Terminal `t9jk` exited 0 and printed `gates research/docket-nwi.65-capacity-holders: ok`. The recorded output was:

```text
gate: fmt 3s
gate: clippy 80s
gate: no-desktop 24s
gate: test 728s
gate: deny 1s
gate: lint-floor 0s
gate: guard-text 1s
gate: script-tests 28s
gate: mac-tests 0s
gate: total 2147s (including slot wait)
```

No interactive test sessions or windows were started. The gate terminal is finished.

## Review notes

- **Standards:** Ready. No open findings on the diff against `3b2a074c235abd938ca3ba306c6e18086bc645a3`. The allocated note is the only tracked change. Its replay uses frozen inputs and reports cohort letters rather than machine names, work-project names, or local paths. Runtime code is out of scope.
- **Spec:** Ready. No open findings. The note covers all six cohorts and gives the setting and holder shares per full interval. It separates directly observed fullness from early estimates and from intervals that had a different exclusion. The proposed staggered trial is untested and is follow-up work. Legacy grants and between-read state cannot be verified more precisely from these snapshots.
- **Risk:** Not applicable. The diff does not change persistence, wire formats, public APIs, shared config, or concurrency.
