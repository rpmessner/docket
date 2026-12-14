# docket-9hn — ready for coordinator review

Commit `8ede78965ddbc76ae864fa6eb5ff2fbcd43ab6bb` on `fix/docket-9hn-plain-labels`. Fetched and merged `origin/feat/docket-dnc.37.3-split-desk` before work and again before the gate: already up to date at `a2617f64d81a3049d6184ea45f22a4620e24ce97`. No push, PR, scratch terminals or desktop windows. The pre-existing untracked ticket file remains untouched.

## Recheck and changes

- Backlog: partly true. An undated deferred row with a conflicting local Go mark showed “Parked date unknown”; a dated row beside it showed its real date. Undated rows now show only the ID in that line. Dates and reasons remain.
- Timeline: confirmed. A chart with creation, note and idle marks also advertised Last commit and Status since. The legend now checks all displayed rows against the current date range. Zooming past a note removes its key; an idle bar crossing the range still counts. A zero-width bar does not.
- Stalled: confirmed. The default list became “Nothing is working on this” in the window and CLI. Specific blocker and unavailable-build explanations stay intact.

**Skills coordinator:** JSON text changed in `docket stalled --json` → `tickets[].accounted.why` and `docket ui state` → `stalled[repo][].why`, not a `reason` field. No key or kind changed. The requested skills search found no old string. A read-only probe ran `dispatch/scripts/go-state.py`’s `stopped_builds()` with both wordings and a stopped control ticket: identical results, only the stopped control returned. README examples filter by kind.

## Try it

Compare `/tmp/d9hn/before/` and `/tmp/d9hn/after/`: `watch-backlog-{658,1198}.png`, `{658,1198}-timeline.png`, `watch-stalled-{658,1198}.png`. The wide Timeline uses a 1198px ticket pane in a split window. In Backlog compare the two dates; on Timeline expect Created, Last note and Idle; in Decisions → Go compare the root and blocked rows. To regenerate offscreen with made-up data from this checkout:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_WATCH_SHOTS="$shots" DOCKET_PANE_SHOTS="$shots" cargo test -p docket-window --locked --lib -- backlog_dates timeline_rows timeline_one_day stalled_go_group
ls "$shots"
```

Native GPUI tests seed temporary checkouts. No browser preview, unit, owner, URL, database, walkthrough or recording applies.

## Review against a2617f6

- Standards: ready. Six scoped files, presentation only, no new state or lint exceptions. No open findings.
- Spec: ready. Rendered regressions failed on the old labels, then passed at both widths. Zoom and CLI JSON covered. No open findings.
- Risk: ready. Matching prose in unknown third-party clients could break; the known skills consumer uses kind. All six CLI stalled tests passed. No pickup, hold, storage or concurrency changes. Unrelated coordinator deprecation banner in the Stalled fixture left alone.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**. Full output: `/tmp/d9hn/gate.log`. 510 Rust test passes across invocations, 0 failures, including 307 window tests. Missing evidence/recommendation warnings came from a CLI fixture.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (512 tests, 0 expectations)
Ran 10 tests in 0.500s
OK
```

Main checkout `docket check`: valid, no errors; unrelated claimed-but-not-running warnings for docket-4bo.11, docket-fq7 and docket-lqi.2. Remaining: coordinator publication and ticket close-out.
