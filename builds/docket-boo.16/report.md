# Home outage design round

[Compare A and B](design.md). I recommend A: the inline Details disclosure keeps the warning with Home and does not cover its heading or ticket titles. B puts the warning under the tabs and keeps the lane positions fixed when Details opens.

I captured 12 matched release images in private Sway with eight fictional projects. At 1276 × 692, current main showed no Home ticket rows without scrolling. Both folded prototypes showed `har-4`. I opened Details, checked all eight project reasons, restored the stub readers, and clicked Try again. Home cleared its warnings and showed the populated On deck lane. The separate Review desk notices did not change as part of that Home retry.

The throwaway prototype is `443a74b3` on `proto/docket-boo.16-outage-notices`. To replay the private fixture and refresh a picture set, run `python3 /var/tmp/docket-boo16-private/capture.py A` or use `B` or `before`. No scratch window remains. Release build, formatting, diff check, and docket check passed; docket reported existing tracker warnings. Nothing was pushed or built for merge.

This round did not measure time to the first populated frame, keyboard behavior, or partial recovery. The design's ticket-check table gives the build checks, including the paired Board benchmark after `docket-boo.9` lands.

## Build paused at the pre-merge benchmark

On `0ddc08a4`, All projects Home folds the notices into one line above the lanes. Details keeps the original reasons and each Try again. No lane or service reader changed.

In private Sway, the fictional project fixture passed Tab, Enter, Space, and visible focus. With 18 notices, the reasons list scrolled on its own, and a three-line reason left its Try again visible. Clicking a reason's Try again while both services were down attempted another read and kept the warnings. Restoring Herdr left the forge notices; restoring the forge cleared Home's warning, kept `har-4`, and filled On deck. The focused GPUI regression test caught a double activation before the keyboard fix and passed after it. `docket check` found no errors and printed existing tracker warnings.

The blocked-only split showed a real Blocked row with zero Finishing up cards. In the separate split with 16 tickets waiting for approval and zero Finishing up cards, the warning still takes one line, but the lane layout leaves the first Blocked row below the fold. No lane change is included.

Provisional fictional-fixture pictures: [Details](/var/tmp/docket-boo16-build-private/after-details.png), [keyboard focus](/var/tmp/docket-boo16-build-private/after-extra-keyboard-focus.png), [blocked only](/var/tmp/docket-boo16-build-private/after-extra-no-finishing-blocked.png), [busy split](/var/tmp/docket-boo16-build-private/after-extra-no-finishing.png).

### Paired outage run before `docket-boo.9`

Medians in ms. Three cold starts and six warm All projects switches per build at 1276 × 692. Board uses release `0ddc08a4`; Home uses the disclosure release on the same base, without the `docket-boo.9` snapshot. Each pair used the same isolated eight-project fixture and refused Herdr and forge reads. Control replies were measured separately from native frames.

| Build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | ---: | ---: | ---: | ---: |
| Board | 2,519.02 | 42.14 | 1,967.34 | 92.91 |
| Home | 2,209.41 | 36.47 | Not detected (0/3) | Not detected (0/6) |

No settled Home frame qualified. A control reply or a lane heading did not count as a row. Raw logs: `/var/tmp/docket-boo16-build-private/premerge-outage-{control,frames}.log`.

Stopped this run at the benchmark while `docket-boo.9` was still pending.

## Build stopped again after `docket-boo.9` merged

Fast-forwarded to `5ba9503463e30d4aba7fbd0091ad83a90ccbd7c4` and resolved the disclosure against Home's new snapshot. The release built. The paired outage rerun used the same eight projects and caches and the pinned `0ddc08a4` Board release, with three cold starts and six warm switches per build.

| Build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | ---: | ---: | ---: | ---: |
| Board | 5,074.87 ms | 143.28 ms | 3,412.61 ms (3/3) | 149.28 ms (6/6) |
| Home | 4,438.22 ms | 150.75 ms | Not detected (0/3) | Not detected (0/6) |

Every settled Home frame showed the folded warning, empty Building and Finishing up lanes, an approval link, and the Blocked heading. No ticket row qualified. The one-minute load on the 16-core machine ranged from 24.1 to 31.7 in the control series and 18.0 to 39.3 in the frame series. Cold control was about twice this ticket's pre-merge run, and 2.8–3.3 times the `docket-boo.9` round-2 run. Treat the timings as a high-load sample, not a clean speed comparison across runs. Raw logs: `/var/tmp/docket-boo16-build-private/integrated-outage-{control,frames}.log`.

**Diagnosis: rows below the fold (a).** In the matched warm diagnostic run, Home already had eight Blocked items. One scroll exposed real rows while both services were still down. On deck also stayed at “Working out the order…”, but that did not prevent Home from rendering the Blocked rows. Board showed tickets and an epic without scrolling. Both pictures are from the same private Sway run, at 1276 × 692 with the same eight fictional projects and endpoints. This reproduces the timed run's first-screen symptom without using real tickets in the pictures.

[Settled Home](evidence/extra/diagnostic-warm-home.png) · [Home after one scroll](evidence/extra/diagnostic-warm-home-scrolled.png) · [Settled Board](evidence/extra/diagnostic-warm-board.png)

Stopped per the benchmark rule. No lane changes, gate run, commit, or final before/after set. The three diagnostic pictures are not a final manifest. No scratch window remains.
