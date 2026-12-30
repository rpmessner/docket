# Collision pilot review: keep score-only

Owner decision brief: `~/dev/utils/docket/builds/docket-p9m.19.5/decision.md`. The coordinator owns the question and any later switch. No code, grants, rank, merge policy, configuration, or ticket status changed.

## Evidence and method

[Week-end JSON](../docket-p9m.19.4/week-end.json), collected at 2026-12-28 00:13 UTC with report script `b275214717da42a4cb635d9729d709ed05abc1a3`. Docket `main` and skills `main` cover Dec 20 21:27 to Dec 27 21:27 UTC. Dotfiles `master` covers Dec 21 00:00:10 to Dec 28 00:00:10 UTC, anchored at its first scored grant. End times are exclusive. The report labels are `docket-467@40833877` and `merge-strategy@ada53f24`. The records do not carry writer or merge-policy versions. Six docket conflict heads on another target are excluded. The slot history includes both docket targets. One early docket trial even names `builds/` and `tickets/` paths that the current rule excludes (#524), along with product paths. The whole week is descriptive, not proof of a single scoring regime. Do not pool policy/target cutovers for the next comparison.

I checked all 43 audit records against the local `sent-back/<owner>/<repo>/<PR>/<head>.json` records and `wait-history.jsonl`. The join matches the initial non-continued `new` start by ticket, before send-back and within the project window, for the same repo and target. I checked the recorded verdict, target tip and roster timestamp, where present. I did not substitute a later verdict or derive start scope from landed files. The Git check re-counted landings and tip merges at the three JSON `merges.cached_target_tip` SHAs, and replayed all 12 `trial_merge_sample.pairs` in temporary bare repositories without writing objects to a source repo.

| Project | Send-back heads / distinct PRs / landed | Per 100 landed | p9m.7 per 100 | Tip merges this week (p9m.7 share) | Scored grants / starts | Unknown input observations (missing PR roster) |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| docket | 17 / 16 / 143 | 11.89 | 6.45 | 112/143, 78.32% (68%) | 378 / 400 | 127,772 (49,469) |
| skills | 26 / 24 / 135 | 19.26 | 3.90 | 112/135, 82.96% (45%) | 284 / 234 | 50,679 (20,080) |
| dotfiles | 0 / 0 / 25 | 0.00 | 0.00 | 6/25, 24.00% (33%) | 30 / 31 | 1,161 (524) |

Sources: `projects.*.merges`, `projects.*.scoring`, `historical_context_docket_p9m_7`. These are local send-backs deduplicated by PR and head, not all merge conflicts. Tip merges count Git topology, not cause. Unknown input counts repeated observations, not jobs. Docket also has 37 unscored grants and 80 unscored starts; the other two projects report none.

## Start-time audit: 43 of 43 send-backs

**Would-have-blocked (R):** `unavailable_roster`, missing `pull_roster` for the matching target. **Would-have-blocked (P):** `unknown_footprint` with the listed number of in-flight blockers. Both are refusals under `CollisionVerdict::permits_start`, not evidence of shared files or conflicts saved. **Unknown:** no matching `new` start in the window before send-back, including one known start before the window. **Would-not-have-blocked:** no comparable record met that classification.

| Project | Would-have-blocked: R / P | Would-not-have-blocked | Unknown |
| --- | ---: | ---: | ---: |
| docket | 3 / 2 | 0 | 12 |
| skills | 20 / 4 | 0 | 2 |
| Total | 23 / 6 | 0 | 14 |

The 29 refusals cover 27 distinct PRs. The pinned report's `conflict_audit.unknown_outcomes` is still correct for its separate question about **exact overlap or a clear miss**: neither verdict appears on any audited start, so `exact_overlap_at_start` and `observed_misses` are both null, not zero. For example, docket #515 names no roster or overlap at its start (tip `29730edb`, `start_roster_at: null`); #562 has a roster from `01:31:33.707Z` at tip `9da5efc5` but cannot establish the footprint. Docket #551 has `design_round` and `after_pick` starts, not a `new` start. Its first `after_pick` did have a score (`2026-12-22 19:51:20Z`, `unknown_footprint`), but the pinned audit excludes that job type. The audit also correctly leaves skills #319 unknown: its start predates the window. This is a coverage and definition gap, not a reason to count later scores as first starts.

Rows below identify `projects.{docket,sk}.conflict_audit.records` by PR and head prefix. Times are UTC (`MM-DD HH:MM:SS`). For rows without a `new` start, the journal did not supply one before the project cutoff. For skills #319 the journal found one outside the window.

| PR | Sent-back head | Ticket | Initial start | Admission at that start |
| --- | --- | --- | --- | --- |
| docket #515 | `762255a50c` | docket-nwi.37 | 12-21 23:04:52 | Would-have-blocked, R |
| docket #551 | `ee6161bb54` | docket-p9m.22 | none | Unknown |
| docket #560 | `4fe97fb4d1` | docket-nwi.45 | 12-22 20:55:56 | Would-have-blocked, R |
| docket #562 | `22416fe046` | docket-nwi.51 | 12-23 01:31:45 | Would-have-blocked, P (61) |
| docket #546 | `a54efc8cc8` | docket-c9s.3 | none | Unknown |
| docket #549 | `4a60de1da5` | docket-xg4.42 | none | Unknown |
| docket #556 | `11b8556a4b` | docket-ys4 | none | Unknown |
| docket #554 | `1122c20e6f` | docket-1ph.10 | none | Unknown |
| docket #561 | `1f9effca3d` | docket-nwi.46 | 12-22 21:50:55 | Would-have-blocked, P (81) |
| docket #554 | `3326851a11` | docket-1ph.10 | none | Unknown |
| docket #576 | `efa24deddb` | docket-c9s.7 | none | Unknown |
| docket #580 | `7572174c7e` | docket-nwi.57 | 12-24 04:24:21 | Would-have-blocked, R |
| docket #627 | `f77ffad3c8` | docket-n0r.15 | none | Unknown |
| docket #632 | `5341370fb9` | docket-n0r.7 | none | Unknown |
| docket #633 | `79f7d3f597` | docket-n0r.9 | none | Unknown |
| docket #642 | `c20c1d3219` | docket-n0r.16 | none | Unknown |
| docket #643 | `ca751ec11c` | docket-1d6 | none | Unknown |
| skills #298 | `67ef0a0508` | sk-xr6.51 | 12-21 18:05:48 | Would-have-blocked, R |
| skills #302 | `89bee550cd` | sk-xr6.38 | 12-20 23:12:43 | Would-have-blocked, R |
| skills #311 | `21381bea93` | sk-xr6.58 | 12-21 20:38:04 | Would-have-blocked, P (17) |
| skills #319 | `ca8837814f` | sk-6us | 12-20 05:27:29 | Unknown, before window |
| skills #314 | `d9dc4ee2e8` | sk-xr6.67 | 12-21 21:37:36 | Would-have-blocked, R |
| skills #323 | `9bc95f1e37` | sk-xr6.35 | 12-20 21:34:00 | Would-have-blocked, R |
| skills #320 | `7905b02aff` | sk-zss.6 | 12-21 22:25:38 | Would-have-blocked, R |
| skills #343 | `ef35ec363e` | sk-xr6.78 | 12-22 23:06:01 | Would-have-blocked, P (12) |
| skills #341 | `35fa1d1fbc` | sk-xr6.84 | 12-23 02:53:55 | Would-have-blocked, R |
| skills #346 | `308ab4b7d1` | sk-xr6.87 | 12-23 07:42:40 | Would-have-blocked, R |
| skills #341 | `d52a1c660f` | sk-xr6.84 | 12-23 02:53:55 | Would-have-blocked, R |
| skills #342 | `5fcd251f86` | sk-xr6.65 | 12-23 04:00:19 | Would-have-blocked, R |
| skills #349 | `fa64cebc6c` | sk-xr6.89 | 12-23 17:50:44 | Would-have-blocked, R |
| skills #359 | `6cd7c3e44a` | sk-xr6.95 | 12-24 01:59:19 | Would-have-blocked, R |
| skills #359 | `0a9cf0d33c` | sk-xr6.95 | 12-24 01:59:19 | Would-have-blocked, R |
| skills #371 | `b426880767` | sk-78y | 12-24 17:13:48 | Would-have-blocked, R |
| skills #386 | `cb12598e77` | sk-xr6.108 | 12-25 18:45:37 | Would-have-blocked, R |
| skills #383 | `c851a187af` | sk-4v2.1 | 12-25 18:23:03 | Would-have-blocked, R |
| skills #399 | `cbbf9764d6` | sk-xr6 | none | Unknown |
| skills #398 | `470a201d40` | sk-4v2.2 | 12-26 04:52:08 | Would-have-blocked, P (12) |
| skills #407 | `d0ac8dc527` | sk-04s.9 | 12-26 16:43:39 | Would-have-blocked, P (12) |
| skills #411 | `be25d53730` | sk-04s.14 | 12-26 21:33:50 | Would-have-blocked, R |
| skills #409 | `4edddc3bfe` | sk-04s.11 | 12-26 16:43:49 | Would-have-blocked, R |
| skills #418 | `1b0676d4c7` | sk-xr6.117 | 12-26 22:05:59 | Would-have-blocked, R |
| skills #410 | `06d8b0be92` | sk-04s.12 | 12-26 17:54:38 | Would-have-blocked, R |
| skills #416 | `528497a7c5` | sk-xr6.115 | 12-26 19:58:38 | Would-have-blocked, R |

## Waits, disjoint work and capacity

- **Waits:** The raw history reproduced `scoring.hypothetical_waits` for all three projects. No project recorded `clear` or an admissible lone-unknown verdict on its pilot target. Of the 377/298/29 censored estimates, 102/95/6 ended on `startable`, `left` or `lapsed`; 275/203/23 were still unresolved at cutoff. For example, every matching observation after docket-e8q's `after_pick` start at `2026-12-21 16:25:15Z` lacked a clearing verdict before `startable` at `16:26:49Z` reset the cycle. This is not a measured 94-second wait. The score-only launch went ahead, and later reads need not treat that job as waiting. Median and p90 are null. The records explain the result; I did not find a fixture-backed miscount that justified changing the script in this round.
- **Trial pairs:** The pinned report sampled 5 docket, 5 skills and 2 dotfiles pairs. Docket #555 at `5a2da310` merged cleanly after `docket-7h9`, `docket-dnc.37.3` and `docket-e7x.3`, but conflicted after `docket-c9s.2` at `65f468bb` on the predicted `crates/docket-window/src/view.rs` (and also on `connection.rs`). Dotfiles #164 was clean after `dot-b1r`. For the other seven trials, the blocker already conflicted with the pilot tip (six), or a recorded head was missing (one). Another 48/42/3 pairs had no later candidate pin in the pinned report, which cannot distinguish nonpublication from a missed pin. These are results for later pinned heads, not proof of disjoint intent at launch or of a needless wait.
- **Capacity:** The pinned reader predates `add_capacity_metrics` (#489) and emits null unconditionally. The snapshots now on disk start Dec 21 at `01:23:25Z`, after all three windows opened. As a separate check I ran the build-base reader's `add_capacity_metrics` over the matching targets and original windows, with no parse problems. It found the partial coverage below. For example, the skills snapshot at `2026-12-21 02:04:11Z` withholds `sk-xr6.40` solely on `unavailable_roster`: actual free slots 0, alternate 1, no replacement. Its actual disjointness is not recoverable from that input. The replay does not carry alternate grants forward or reconstruct absent inputs. The snapshot data do not identify any definitely disjoint job delayed by enforcement this week.

| Project | Covered seconds of 604,800 | Actual idle-slot seconds with other eligible waiting work | Ticket grants displaced on sampled reads | Replacements | Extra machine idle slot-seconds on those reads |
| --- | ---: | ---: | ---: | ---: | ---: |
| docket | 426,693 | 0 | 378 | 0 | 886 |
| skills | 458,797 | 0 | 277 | 0 | 749 |
| dotfiles | 467,982 | 0 | 28 | 0 | 70 |

The last column is the report reader's `additional_machine_idle_slot_seconds_on_displacement`, over covered intervals. Do not sum across projects: they share the same machine slots. These numbers are a same-read sensitivity check, not a model of an enforced week. They cannot establish that enforcement leaves slots free only when there is no disjoint work.

## What the switch does and how to undo it

`collision_enforce` is a machine-local list of project prefixes, empty by default (`docket-p9m.19.2`). Enforcement skips blocked jobs in both rank passes and rechecks the selected grant at redemption. A known disjoint job can use the free slot; an unreadable roster or incomplete paths may prevent proving a job disjoint. Remove the pilot prefixes to return to score-only. Keep the history and reconcile any already-redeemed, unresolved launch; rollback does not discard that launch or its claim. No merge rule changes. The #505 formal result checked exclusion and one redemption within eight model bounds and caught three seeded bugs. Its two pinned gaps were subsequently addressed by #512 (unknown candidate alone) and #510 (retain an edited claim on late launch-failed). That is implementation evidence, not evidence of pilot savings. I did not exercise the mode switch or rollback on live projects.

## Follow-ups for the coordinator

| Title | Why | Area |
| --- | --- | --- |
| Track a predicted wait through settlement | A score-only job leaves the queue after receiving a real slot. Keep measuring the original comparison until the blocker clears, scope changes, or the observation ends. Record why a wait ended. Separate exact waits from missing-input refusals and distinguish a stale roster from an unavailable read. | Docket slots, wait history, report |
| Attribute send-backs to the original file-editing round | Build on #487's launch/publication join. Include a verified first `after_pick` round when design precedes work, and report pre-window starts separately. Keep the first pinned verdict, distinguish safety refusals from exact predictions, and test both. | Docket report and Dispatch launch/publication evidence |
| Capture a versioned score-only comparison with coverage | Start with the current capacity and launch readers. Record target, installed scorer and effective merge policy at cutovers, preserve capacity days before retention expires, and check complete roster/footprint coverage and usable trial pins. Split at changes. If the owner later approves blocking, compare with this immediately preceding score-only week and report actual wait, idle capacity and conflicts under the same policy. | Pilot operations, capacity and report |

## Review notes

- **Standards:** No product diff or commits against `30602ff23f8e89db94595f1f3fdb112a87aba8cb`. Reviewed both main-checkout documents for repo layout and plain prose. The coordinator chose `decision.md` so the dispatch round briefs stay intact. No Important or Critical findings in the docs.
- **Spec:** Checked the decision against the ticket and collision spec. It offers all three choices and leaves enforcement off pending the owner. The audit distinguishes a policy refusal from a conflict prevented; the wait review distinguishes a later clean merge from disjoint work at launch. No measured disjoint delay, wait distribution, or true observed-miss rate is recoverable from this week. No Important or Critical findings in the docs.
- **Risk:** No persistence, wire, public API, config or concurrency changes. The main remaining risk is deciding from almost entirely unavailable or incomplete start inputs. Neither live rollback nor an alternate week of actual scheduling was verified.

## Verification and gate

From the build worktree, `nice -n 19 python3 -B /var/tmp/docket-p9m.19.5-pilot-review/audit.py` exited 0: matched 43 local send-back records and their initial starts or missing start, reproduced censoring, and read the partial capacity metrics. `nice -n 19 python3 -B /var/tmp/docket-p9m.19.5-pilot-review/verify_git.py` exited 0: matched the three pinned landing/tip-merge totals and all 12 trial results, including the predicted path in the docket #555 conflict. No source Git objects or live records were written. No preview, scratch window, or child terminals started. The worktree stayed at `30602ff23f8e89db94595f1f3fdb112a87aba8cb`; `git diff --check` against that base passed. No code change or final commit, so the brief's final code gate and post-commit gate recording do not apply.
