# docket-jy1 — Pull request rate limits

`d8e95affb45f056a801f4a26ce2a34a78bfb99c2` on `fix/docket-jy1-rate-limit`. Per coordinator, fast-forwarded to `22dd73b3` and cherry-picked the separate board fixture repair `ab2f89be` as `800c680e` first. Clean worktree. No push or PR.

Local pull listings in a window now share one GitHub deadline. A primary rejection triggers one bounded `gh api rate_limit` lookup for `resources.graphql.reset`. The existing stale header says “GitHub rate limit reached. Pull requests refresh again at HH:MM.” in local time. Secondary throttles and missing or unusable resets wait two minutes. The next tick after expiry retries automatically. Normal cadence stays at 60 seconds.

## Polling cost

**180 GraphQL points per hour per repo per open window** for the measured single-page listings, including empty ones. In isolated scratch HOME windows I logged the window's `gh` argv at launch and through the first periodic refresh. One repo: 1 call at t=0 and 1 at t=60. Three repos: 3 calls at each boundary. Each `gh pr list` issued one GraphQL request. With gh 2.106.0, `gh api rate_limit` showed 1894→1897 for skills and 1944→1947 for docket in clean samples. The counters also showed concurrent usage and different reset buckets, so I replayed each captured query and variables adding `rateLimit { cost }`: skills (0 open), dotfiles (0), docket (6) all returned 3. Instrumentation calls excluded.

60 × 3 = 180 points/hour for one repo, 540 for three. Pagination, focus, manual refreshes, approvals and other tools can add cost. At 28 window/repo pairs the periodic reads alone would exceed 5,000/hour. This doesn't establish the actual account-wide mix. If polling dominates, measure a lighter first pass without files and check details, fetching details only where necessary while preserving fresh checks for approval. No cadence or query change here.

## Evidence

- Before: the fake GraphQL rejection rendered “GitHub unavailable or offline” and never retried at the short reset. After: at 658 and 1198 the only calls were `pr list`, `api rate_limit`, then `pr list` at the exact reset second (1797528597 and 1797528616). Both recovered without input. `evidence/manifest.json` pairs the four `Request::Shot` PNGs.
- Three concurrent fake repos: 3 startup listings, 1 shared reset lookup, no calls on two intervening Pull requests entries, 3 automatic listings at 1797528610. A fake DNS failure produced a byte-identical 658 PNG to the old offline notice. No live window driven, no scratch windows or child terminals left.
- Focused pull tests: 13 passed. `docket check` valid in main. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0: 652 window tests passed, 0 failed; advisories, bans, licenses and sources OK; lint floor OK (68 entries, 6 crates); text guard OK (1096 tests, 0 expectations); Python 10 + 29 OK.

## Review notes

Reviewed `4f201419...d8e95aff`, isolating the ticket from the coordinator-directed integration and fixture commits.

- Standards: extended the existing refresh machine and TABLE checks; fixed typed decoding, UTF-8 handling and lint issues. No lint exceptions.
- Spec: the old sanitizer lost the rejection reason. The window now recognizes it before sanitization, without exposing stderr. Preserves offline messaging and cached rows. Secondary and queued-publication coverage passed.
- Risk: a worker already queued could issue an extra call (red: two calls instead of one). Fixed with a worker-side check as well as the scheduling guard. Only workers serialize reset probes. Verified concurrent recovery above. No storage, public API, shared config or wire changes.
- No outstanding Critical or Important findings. Not tested by exhausting a real account or on macOS. Scope is local window polling, not other processes, far-machine snapshots or explicit approval validation.

## Try it

Native GPUI; no browser preview, unit, URL, database, walkthrough or video. In this worktree, `bash .pi/jy1/replay` runs the scratch-only fake-gh demo on silent workspace 15, saves `notice.png` and `after.png` under the two printed scratch directories, checks the three calls and closes the windows. Expect the local reset time, then “No open pull requests.” The script is untracked; the coordinator can use the evidence manifest after retirement.
