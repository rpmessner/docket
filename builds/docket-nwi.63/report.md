# docket-nwi.63: first-week slot wait tails

Added `notes/2026-12-27-research-slot-wait-tails.md`. No product, settings, or slot-record changes.

## Findings

All four projects that missed the target spent at least 95% of their all-job p90-tail time covered by reads at most 60 seconds apart with no slot free before rank.

| Job | p90 | Evidence at the p90 |
| --- | ---: | --- |
| Docket new | 18,457 s | Full for 17,522 s. Other jobs took openings for 212 s, and a lapse pause accounted for 723 s. |
| Docket design round | 30,029 s | Full for 26,487 s. Other grants, longer read gaps, and a short pause accounted for the rest. |
| Skills new | 4,126 s | Full for 4,014 s. Other jobs took the openings for the remaining 112 s. |
| Foreman new | 3,187 s | Full for 3,123 s. Other jobs took openings for 64 s. No foreman grants lapsed in-week. |
| Dotfiles new | 2,597 s | Predates the capacity journal. Lifecycle replay shows holders at or above the latest logged total throughout. |
| Dotfiles fix round | 11,115 s | Full at every covered read interval. Finishing priority needed an opening. |

There were 22 unused grants recorded as lapsed. Pauses and read gaps were secondary in the named tails. Grant-to-redemption p90s, where recorded, were 76–90 s across the four projects. In one skills tail, a gap could account for at most 126 s. The history cannot date the actual slot release inside the gap or prove when a coordinator received a notice. Some early waits cannot be fully attributed because the capacity journal had not started. The note separates those periods from observed saturation.

## Proposed follow-ups, in order

1. Split full capacity by working turns, launching and starting reservations, and unredeemed grants, alongside the configured total. If working turns dominate, trial spreading approval and finishing bursts before asking the owner about a different total. If reservations dominate, shorten that path. Do not change rank tiers on this evidence.
2. Trace notice delivery and redemption for the unused grants. Address prolonged lapse pauses if the trace supports it.
3. Record failed and missing capacity observations separately. After a change, repeat the week comparison with the same grant-cohort p90 and count waits still open at cutoff.

## Evidence

- Ran `docket capacity report --json` against isolated per-project and per-kind projections. Reproduced all five project p90s and the six job-kind p90s above. The wait snapshot SHA-256 matches docket-nwi.22. The private copies and verifier are in `/var/tmp/docket-nwi.63-wait-tails/`.
- Ran the note's embedded replay on the untouched snapshot copies. The verifier (`python3 verify.py "$note"` from the scratch directory) extracts and reruns the published script. It confirmed all six printed tail rows against the replay and CLI, all five project p90s against the CLI, and the 95% result for all four pooled tails.
- Main-checkout `docket check` returned `valid: true`, zero errors, and six ticket-state warnings. `git diff --check` passed against the brief base and updated `origin/main`. The branch is clean.
- Note commit: `1e86edf7062ab7ca96cb7f5cfc32e7f69ee80ff2`. At the coordinator's request I merged cached `origin/main` at `71098799036ce4fa26f92d0a0292c3457d3a91bd`, which carried the zbus advisory fix. The note is the only branch change relative to that tip. No fetch or push.

## Final gate

From the main checkout:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.63 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Passing HEAD: `92eced7f664f379d47a30af0620cfdddfcb31248`. The recorded command list contains one command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. The receipt is `~/dev/utils/docket/builds/docket-nwi.63/gates.json`. Terminal `t9fq` exited 0 and printed `gates research/docket-nwi.63-wait-tails: ok`.

```text
gate: fmt 2s
gate: clippy 66s
gate: no-desktop 27s
gate: test 816s
gate: deny 1s
gate: lint-floor 0s
gate: guard-text 2s
gate: script-tests 28s
gate: mac-tests 0s
gate: total 1437s (including slot wait)
```

The earlier gate terminal `t9c6` was canceled while queued after the base moved; it had not run the checks. No interactive test sessions or windows were started.

## Review notes

- **Standards:** No Critical, Important, or Minor findings on the branch-authored diff against `0d061683ebaf2460c65cac62e08e16584f37658c`. The single note stays on the docket-allocated path and includes runnable evidence without publishing raw history, machine names, or private project identifiers. Runtime code is out of scope.
- **Spec:** No open findings. The six named tails and four hypotheses are covered with quantified evidence. Early history and between-read uncertainty are explicit. The ranked follow-ups leave the existing rules alone. A new live-week measurement after a change is future work, not part of this analysis.
- **Risk:** Not applicable to the note-only change. No persistence, wire format, API, shared configuration, or concurrency changes were authored on this branch.
