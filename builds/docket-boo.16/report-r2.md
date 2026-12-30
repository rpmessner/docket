# Home outage disclosure

Captured: 151a852079e9b14d3c930f4d3f262709f9dbeaf2 7f9e79343ace62f02ec6a738d131803bf9391983

All projects Home now folds read warnings into one line. Details opens the original reasons in place, with a Try again on each row. The summary Try again stays visible. After `docket-boo.9` moved Home to the window snapshot, retrying Landed alone left the pull-list warning stale. Try again now also refreshes the existing pull listings for Home's scope. The lane layout and the Graph menu did not change.

## Try it

Open All projects Home while the readers are unavailable. Tab to **Details**, then press Enter or Space. Check that the reason list opens, each project has its original reason, and Try again stays visible. Restore the readers and click **Try again**: the warning clears, `har-4` remains in Finishing up, and On deck fills.

[Matched picture manifest](evidence/manifest.json): wide, split, details, and recovered. Base and head are normal release builds in private Sway with the same fictional projects, theme, sizes, and reader stubs. The recovered base was opened with both readers available because its Home retry does not refresh the pull listings. The recovered head was captured after retrying in place.

The head passed native checks for [visible keyboard focus](evidence/extra/head-extra-keyboard-focus.png), a [wrapping reason with Try again still visible](evidence/extra/head-extra-long-reasons.png), and a [bounded list with the last project reachable](evidence/extra/head-extra-bounded.png). The list fixture has 16 projects. A [failed retry](evidence/extra/head-extra-failed-retry.png) kept the notices; [restoring Herdr alone](evidence/extra/head-extra-partial-recovery.png) left the forge reasons. A [blocked-only split](evidence/extra/head-extra-no-finishing-blocked.png) shows a real Blocked row with no Finishing up cards.

## Accepted gap in the busy split

At 1276 × 692 with 16 approvals waiting and no Finishing up cards, the warning takes one line, but the first Blocked row is below the fold. On deck says “Working out the order…” while Herdr is down. The rows are not missing: one scroll reveals them with both services still offline. The owner accepted leaving the lanes for a separate design in `docket-q-1af519bf3cbc9691`.

[Busy split at head](evidence/extra/head-extra-no-finishing-crowded.png) · [Diagnostic Home](evidence/extra/diagnostic-warm-home.png) · [Home after one scroll](evidence/extra/diagnostic-warm-home-scrolled.png) · [Diagnostic Board](evidence/extra/diagnostic-warm-board.png). The diagnostic Board and Home frames are from one matched fictional-fixture run, not pictures of the timed fixture.

## Paired outage benchmark

Medians in milliseconds. Each build had three cold starts and six warm All projects switches at 1276 × 692. Each pair used the same private eight-project fixture and caches with both readers unavailable. The Board release was `0ddc08a4` in both runs. Control replies and native frames were measured separately. A lane heading did not count as a populated frame.

**Before `docket-boo.9`**: disclosure release on `0ddc08a4`.

| Build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | ---: | ---: | ---: | ---: |
| Board | 2,519.02 | 42.14 | 1,967.34 | 92.91 |
| Home | 2,209.41 | 36.47 | Not detected (0/3) | Not detected (0/6) |

**After `docket-boo.9`**: disclosure release on `5ba95034`, before the retry-only fix found in native testing.

| Build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | ---: | ---: | ---: | ---: |
| Board | 5,074.87 | 143.28 | 3,412.61 | 149.28 |
| Home | 4,438.22 | 150.75 | Not detected (0/3) | Not detected (0/6) |

In the second run, the one-minute load on the 16-core machine was 24.1–31.7 in the control series and 18.0–39.3 in the frame series. Cold control was about twice the first run and 2.8–3.3× the `docket-boo.9` round-2 run. The numbers are a high-load sample, not a clean speed comparison across runs. Raw logs: `/var/tmp/docket-boo16-build-private/{premerge,integrated}-outage-{control,frames}.log`.

## Gate

At the captured head, formatting passed. The full gate stopped at Clippy on Rust 1.101.0. All eight lint locations reproduced on clean `151a8520`: the seven known `docket-cc1` findings and `bufreader_stdin` at `docket-cli/src/connect.rs:61`. No branch-only lint was reported.

The remaining steps passed separately: no-desktop build, 2,801 Rust tests, dependency policy, lint floor, text guard, 116 script tests, and 36 Mac checks (one skipped). An earlier run hit `/tmp`'s quota making Git fixtures; the tests at the captured head used an isolated `/var/tmp` directory. Gate logs: `/var/tmp/docket-boo16-build-private/next-*.log`. `docket check` found no errors. No scratch window remains. The branch is committed, not pushed.
