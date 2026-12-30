# docket-boo.9 — stopped at check 9

## Round 2: shared window snapshot

Home now uses the window’s installed model on the first paint in both scopes. Home’s lanes and footer use the same ticket facts and frame clock. The background Home read no longer runs the CLI ticket-state report: it reads only recent merges and Git closure order, caches them by project, and merges the results into subsequent frames. The existing notice layout is unchanged. The CLI remains a separate, passive one-shot reader.

I built the release candidate and repeated the benchmark in private headless Sway at 1276 × 692. Board was `0ddc08a461cb2481cebf904759532d6debf44149`; Home was the uncommitted candidate on that base. Every start used the same private eight-project checkout set and fresh copies of the same history, checkpoint and install receipt. The normal fixture answered with an available empty Herdr roster and successful empty forge listings. The outage fixture used an unavailable Herdr socket and refused forge reads. No live owner services or windows were driven.

Medians in ms. Each build/case/series had 3 cold starts and 6 warm switches; Board and Home ran as pairs, alternating which ran first. Control was measured separately from frame sampling. Frame timing starts at the same point as control and stops at the first sampled native frame with All projects and populated ticket content, not a skeleton.

| Case | Build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | --- | ---: | ---: | ---: | ---: |
| Normal | Board | 1,806.26 | 39.06 | 1,777.13 | 91.31 |
| Normal | Home | 1,809.76 | 36.70 | 1,856.59 | 97.74 |
| Outage | Board | 1,548.60 | 28.24 | 1,683.57 | 86.22 |
| Outage | Home | 1,589.27 | 34.30 | 1,603.27 in 1/3; no median | Not detected in 6/6 |

**Stop:** In the normal case Home’s first populated frame was 79.46 ms later cold and 6.43 ms later warm. Warm control was faster, but that does not meet the first-frame check. These are sampled results, not a diagnosis of the remaining render cost; the warm difference is smaller than the sample interval. All normal end samples showed populated rows. In the outage warm end samples the unchanged notices occupied the viewport. The single qualifying outage cold frame appeared before those notices filled the pane. The outage control medians also regressed; the data do not support saying the only remaining gap is notice placement.

Raw samples, fixture request counts and `benchmark-paired.py` are in `/var/tmp/docket-boo9-build-private/` (`normal-control.log`, `normal-frames.log`, `outage-control.log`, `outage-frames.log`). The measured Home binary is `bin/docket-home-round2` there (SHA-256 `43e36ff71444dac7838571456983035fb8a5512b6738e77c37a97c8dce0fdd00`). The release build and `git diff --check` ran; unit tests, the full gate, ticket-state parity and final matched pictures did not run after the stop. No commit was made and no scratch window remains.

## Round 1: initial Board retirement

Board retirement and option B’s Graph menu are in the worktree, uncommitted. I fast-forwarded to `0ddc08a461cb2481cebf904759532d6debf44149` (#678) and kept Timeline removed. This is not ready to try or merge. No full gate, full ticket-state parity check, or final picture manifest was run. The [evidence directory](evidence/) has the five new-base Board pictures and incomplete Home previews; it is not a reviewable before/after set. The scratch windows are closed.

## Check 9

Medians in milliseconds; each control run has 3 cold starts and 6 warm switches. The frame runs are separate so compositor sampling does not affect the control series.

| Release build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | ---: | ---: | ---: | ---: |
| Saved Board (`d02f13f6`, [original report](../docket-boo.1/report.md#scratch-board-baseline)) | 1,708.70 | 40.45 | — | — |
| Current Board (`0ddc08a4`) | 1,623.40 | 28.09 | 1,702.65 | 88.47 |
| Home candidate (uncommitted on `0ddc08a4`) | 1,609.74 | 38.28 | 1,723.42 | Not verified in 6/6 switches |

Home cleared the saved control targets, but was 10.19 ms slower warm than the current Board control. The cold populated-frame median was 20.77 ms slower than current Board. For warm Home, the sampled frame at the end of each 750 ms post-reply observation still showed the outage notices in the ticket viewport instead of ticket rows. The sampler looks back for the first populated frame only if the end sample qualifies, so this is a failure to verify a warm first-populated time, not a measured lower bound for the first frame.

Both current builds ran `ui send board` → `ui send all-projects` in private headless Sway at 1276 × 692 with Herdr unavailable and the same private copy of eight projects, slot history (706,413,304 bytes), checkpoint (85,862,166 bytes), and install receipt. The saved Board run used smaller copies and higher system load. Board frame samples required a project section and its epic tiles; Home samples required the All projects header and populated blocker text, not the skeleton. Raw logs and `benchmark.py` are in `/var/tmp/docket-boo9-build-private/` (`board-control.log`, `home-control.log`, `board-frames.log`, `home-frames.log`). The measured Home binary is `bin/docket-home-release` there (SHA-256 `70f8d5580d50342bf0187a9811385d7fb359844e1707ab86a79eec7583b68281`).

## Cause and proposed fix for this ticket

- **First paint depends on the wrong read.** The original Home waits on a 200 ms poll for a page keyed to the exact scope. A switch invalidates that page even when the window already has the tickets and status evidence. The measured candidate renders from the window model when the supplemental page is missing. That removed the poll from the cold paint path, but the late supplemental page can still displace all the rows on warm entry. Keep the latest complete window snapshot available to Home in both scopes. Derive the lanes and footer from that snapshot and one clock; refresh in the background rather than waiting for the next poll. Keep a separate loading state only when the window has no snapshot for the selected project(s).
- **Home reads the evidence twice.** The supplemental reader calls the CLI’s full report path, which reloads records, reads Herdr and pulls, and passively replays slot history. The window already collects these inputs for the other ticket views, and Home recomputes the rows from those window inputs. Have the window share those observations instead. Read only Home’s extra Landed/closure data off the UI thread, cache it by project, and merge it in without replacing the existing rows. Keep the CLI a passive one-shot reader. This gives the parity check one window snapshot to compare, rather than depending on which read finished first.
- **Outage notices crowd out the answer.** The warm frame showed a Herdr notice, a pull-read notice and repeated recent-merge errors, each with its own Retry row. Keep a visible warning and Retry, but group the repeated project errors behind one disclosure so ticket rows stay in the first viewport. Keep the per-project reasons in the disclosure. Verify the revised notice layout in the same narrow split before shipping.

I’m confident that removing the exact-scope poll gate and bounding the notices will let warm Home show real rows immediately when the window already has a snapshot. I’m not confident yet that Home will beat Board’s **88.47 ms** warm median: control alone was slower than current Board, and synchronous lane/layout work still needs measuring. Cold is less certain: the candidate already bypassed the poll and missed by about one compositor sample. Removing the duplicate startup read should reduce contention, but only a fresh, alternating Board/Home release run can show whether it closes the cold gap. Re-run both control and first populated frame, including the outage case, before continuing to the gate and final pictures.
