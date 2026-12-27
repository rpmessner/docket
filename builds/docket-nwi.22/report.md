# docket-nwi.22: build slots live week

Partial handoff. The docs and measurements are verified. The full gate is blocked by the existing zbus advisory, and the owner has not tried project reordering yet.

## What changed

- `notes/2026-12-27-check-build-slots-live-week.md` records the week from the merge of #456 at 2026-12-20 16:01:42 UTC through the exclusive cutoff of 2026-12-27 16:01:42 UTC. It includes the project totals, 24 raw job-kind rows, a first-start comparison, exact commands, and the reusable scratch projection script.
- `README.md#build-slots` explains guarantees and lending, the total and project order controls, live grants, and the read-only history report. It links to the results and replaces the old first-come capacity example.
- Docs-only commit `725da1f73de3bdd3c4a87e35b6a1b87b710eec38` on `docs/docket-nwi.22-live-week`, based on `0d061683ebaf2460c65cac62e08e16584f37658c`. No changes to live slot state, settings or dependencies.

## Figures

| Project | Slot-wait median | Slot-wait p90 | Under 10 min? | All-job Go to start p90 | First-start p90 | Prior baseline |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| docket | 28 s | 4 h 2 min 10 s | No | 69.03 h | 21.30 h | 13.2 h |
| skills | 0 s | 1 h 56 s | No | 44.50 h | 21.90 h | 2.9 h |
| dotfiles | 1 s | 43 min 17 s | No | 17.36 h | 9.23 h | 1.4 h |
| form-engine | 0 s | 23 s | Yes | 49.90 h | 37.48 h | None |
| foreman | 2 s | 53 min 7 s | No | 45.83 h | 24.15 h | None |

The earlier baseline selects tickets with Go in the prior week and measures their first starts. The live first-start column is the closest history-only comparison. The start sources, Go selection and percentile method differ (session logs, original Go selection and linear interpolation in the prior study; observed starts, ranked Go timestamps and nearest rank here). The all-job column includes later rounds and carried-in Go. Neither Go-to-start column isolates slot wait.

## Evidence

- Ran the installed `docket capacity report --json` against three isolated projections of the 16:05:57 UTC snapshot. The note contains the exact projection and report commands and their per-project and per-kind figures. The snapshot, projection and verifier are in the private `/var/tmp/docket-nwi.22-live-week/` directory, not in Git.
- Ran `python3 verify.py` from that scratch directory, with the note as its sole argument. Output:

  ```text
  24 printed per-kind rows match D13 exactly
  5 project rollups match D13, including totals and target verdicts
  5 first-start rows match D13
  D13 fixture: pre-window grant excluded, carry-in preserved, cutoff exclusive, kinds pooled, first start only
  ```

- `docket check` in the main checkout returned `valid: true`, `errors: []`, with existing ticket-state warnings. The pre-commit worktree check also returned valid. `git diff --check 0d061683ebaf2460c65cac62e08e16584f37658c...HEAD` exited 0. The worktree was clean after committing. `git diff --exit-code 0d061683ebaf2460c65cac62e08e16584f37658c HEAD -- Cargo.lock Cargo.toml deny.toml` exited 0, with no dependency or policy changes.

## Final gate

Started once in Herdr `t98m` (`scratch=1`, `ticket=docket-nwi.22`). It exited 1. No passing HEAD receipt. Tested HEAD: `725da1f73de3bdd3c4a87e35b6a1b87b710eec38`.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.22 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded command list is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Output from `~/dev/utils/docket/builds/docket-nwi.22/gate-fail-1.log`:

```text
gate: fmt 2s
gate: clippy 41s
gate: no-desktop 15s
gate: test 595s
advisories FAILED, bans ok, licenses ok, sources ok
gate: deny 1s
gate: total 654s (including slot wait)
```

Fmt, clippy, the no-desktop build and workspace tests passed. The only observed failure was `cargo deny` on RUSTSEC-2026-0724 for `zbus` 5.19.0 and 6.6.0, already present on the base. `scripts/gate.sh` stopped at deny, before the lint-floor, text and Python checks. The coordinator is filing the dependency fix separately. Rerun the same full gate after that fix reaches this branch. No gate or dependency exceptions were added.

## Try it

This is the owner's check in the installed window. No preview, seed, screenshot or recording applies. No window or test session was started.

1. Open **Docket** on **Local**. Choose **All projects** and open **Work approvals → Approved → In hand**. Find two unparked projects with jobs marked **Waiting for a slot**. Expand the rows and note their places in line. Use two jobs competing for shared slots in the same ranking tier, not a guaranteed reclaim or an existing grant. If there is no such pair, try when both projects have comparable waiting work.
2. Open **Projects** and drag the lower-ranked project's row above the other by its grip. From the keyboard, move to that row with the arrow keys and press **Alt+Up** as needed. The picker saves the new order immediately. Reopen it to check the order stayed saved.
3. Return to the waiting rows. After the queue refreshes, the moved project's comparable shared-slot job should have the earlier place in line. Existing grants and running builds should stay put. Tell the coordinator the two projects and the before/after places. Restore the old project order if the move was only for the check.

## Follow-ups

- Investigate the long slot-wait tails. Start with new starts and design rounds in docket, new starts in skills and foreman, and new starts and fix rounds in dotfiles. Check full capacity, grant lapses and gaps between rank reads before proposing rule changes. Repeat the same week measurement after any fix.
- Add time bounds and project rollups to `docket capacity report`. Keep pre-window carry-in state and pool samples before computing percentiles. Verify the CLI against a fixture with waits crossing both boundaries and several job kinds. Coordinator to file in Backlog.

## Review notes

- **Standards:** No Critical, Important or Minor findings on the two-file diff against the brief's base. The README uses the current picker controls rather than the obsolete Move up and Move down buttons. The note keeps the rerun script but no machine-specific paths or ticket-level history. No source, config or tolerance changes.
- **Spec:** No open findings on the docs or measurements. The note covers the full week and all five observed projects, distinguishes the baseline cohort and lists the raw job-kind rows. The owner interaction is intentionally unverified pending the Try it above. The full gate remains blocked as recorded above.
- **Risk:** Not applicable to the docs-only diff. The analysis used a read-only snapshot and wrote only to the isolated scratch directory. The failed advisory is not introduced by this diff.
