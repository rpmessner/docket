# docket-zoc report, round 2

Branch `docs/docket-zoc-github-audit`, commit 10c55426 (round 1: ed9f98c1). Note: `notes/2026-12-25-research-github-usage.md` (the `docs/research` path is refused by the commit hook; see report.md).

## What changed

The coordinator's measurements are in the note, with source and time, and the matching "not measured" cells are replaced. Nothing else was touched.

| Number | Source | Time |
|---|---|---|
| GraphQL used 2,034 → 2,058: 24 points in 55 s, ~26/min, ~1,570/hr | coordinator, `gh api rate_limit` `.resources.graphql.used`, REST | 17:57:19 and 17:58:14 UTC; reset 18:05:06 UTC |
| 1 window process running | coordinator, `pgrep -fa 'docket ui'` | same time |
| ui-o-matic: 0 Actions runs since 2026-11-25 | coordinator, `actions/runs?created=>=2026-11-25` | 2026-12-25 |
| we_go_next_dev: 31 runs (18 pull_request, 13 push) | same | same |
| Actions minutes | not measured | |

Derived (arithmetic, labelled in the note): code says up to 360 list queries/hr for one window, so ~4.4 points per query; one window is ~30% of the 5,000/hr allowance. The window's share versus coordinators and builds is **not separated**. The earlier owner sample (29/min) agrees with the 26/min measurement.

## Conclusions

- One window alone keeps a steady ~1,500 points/hr, leaving little headroom for bursts. Tickets 2 and 3 (idle ticks, per-read cost) are the levers.
- Only one window ran, so multiple windows did not cause today's refusals. The refusal cause stays **unknown**; the secondary-limit candidate now needs bursts from other sessions, since the average is low. Not measured: usage at the time of the refusal (12:34–12:39 EST); only the 17:57 UTC sample exists.

## Ranked table

| # | Project | GraphQL/hr per window (code) | Actions runs, 30 d |
|---|---|---|---|
| 1 | docket (baseline) | 60 list reads + per-PR detail reads | not measured; no workflow |
| 2 | skills | 60 | not measured; no workflow |
| 3 | dotfiles | 60 | not measured; no workflow |
| 4 | form-engine | 60 | not measured; no workflow |
| 5 | we_go_next_dev (parked, still ticks) | 60 | 31 (18 pull_request, 13 push); minutes not measured |
| 6 | ui-o-matic | 60 if listed | 0 |
| 7 | foreman (old) | 60 | not measured; no workflow |

Order among repos is a hypothesis (open-PR counts not read). Measured total, not per repo: ~26 points/min.

## Proposed tickets (not filed)

1. **Record why GitHub refused a read.** For you: the next refusal is explained from one log line (exact message, `retry-after`, `rate_limit` snapshot). How to check: force a refusal in a test double; the line appears; throttle tests stay green. Evidence: refusal cause unknown.
2. **Stop ticking pull lists for repos nobody is looking at.** For you: parked repos and repos with the pulls screen closed stop reading each minute. How to check: parked repo, pulls screen closed, no `gh pr list` for 10 minutes; opening the screen reads at once. Evidence: `fetch_pulls` ticks every repo (`pulls.rs:450-460`); one window measured at ~1,570 points/hr.
3. **Make the pull list read cheaper.** For you: check rollups and file lists are fetched only for PRs whose head changed. How to check: points per read (`rate_limit` before and after) drop with one open PR; rows unchanged. Evidence: `forge.rs:172` fields; ~4.4 points/query derived.
4. **Share one reader across windows: low, defer.** Only one window ran on the day; do it only if 2 and 3 leave two windows over budget.
5. ~~ui-o-matic double CI~~: **dropped** (0 runs in 30 days).
6. ~~Measured baseline~~: **dropped** (done). Optional leftover: Actions minutes for we_go_next_dev (low value).

## Review notes

- **Standards:** docs only; no code, workflow or config change; no work_mac or work project names.
- **Spec:** numbers carry source and time; ranking and tickets updated; the refusal cause is stated as unknown with evidence.
- **Risk:** none.
- Unverified: per-repo point split, the share from coordinators and builds, minutes, usage at refusal time. I did not take any measurement myself (shell has no `gh` login); all new numbers are the coordinator's.

## Gates

Command: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-zoc --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
Terminal t82k. Test sessions: none.
