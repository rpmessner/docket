# docket-zoc report: GitHub use audit

Branch `docs/docket-zoc-github-audit`, commit ed9f98c1. Note: `notes/2026-12-25-research-github-usage.md` on the branch.

**Deviation:** the brief asked for `docs/research/github-usage-2026-12-25.md`. The commit hook refuses that path ("not a document layout path"); `docket doc path note research github-usage` gives `notes/2026-12-25-research-github-usage.md`, so the note lives there.

## Headline

- **No live measurement was possible.** `gh` is not logged in in the build shell (no `GH_TOKEN`), so `rate_limit` and `actions/runs` could not be read. **Quota spent by the audit: 0 points.** I did not look for a token.
- **Biggest cost is mechanism, not one project.** Each docket window runs `gh pr list --limit 1000 --json …statusCheckRollup,files,…` (GraphQL, with two nested connections per PR) for **every** readable repo every 60 s (`PERIOD`, `refresh.rs`), driven by a 1 s tick (`pulls.rs:414`). Not gated on the Pull requests screen being open, and parked repos still tick (parked is skipped only for manual refresh, `pulls.rs:457`). Up to 6 GitHub-backed repos × 60 = **360 list queries/hour per window process**; each process has its own cache and limit, so windows multiply it. Window count on the day: not measured.
- Owner's observation (29 points/min, ~1,730/hr) is consistent with a few windows × several repos with one or two open PRs. Fit only, not proof.
- **Why GraphQL refused with points left: unknown.** Most likely a secondary (burst) limit worded like the primary one, since `rate_limit` reports only the hourly budget; the startup fan-out is a plausible burst. Second: a different token/user than the one `rate_limit` read. No evidence was captured to choose. Window code treats "already exceeded" with `remaining > 0` as a 60→480 s backoff (`throttle.rs`).
- Other callers are light: `recheck.py` (every 900 s, `gh pr list --head` only per finished build), `docket pull show` / merge guard (per merge), `docket stalled`. Hooks only parse `gh pr merge`; the daily backup timer and foreman units use no `gh`.

## Ranked table

Per-hour figures are call counts from code, not measured points.

| # | Project | GraphQL/hr per window (code) | REST | Actions 30 d |
|---|---|---|---|---|
| 1 | docket (baseline) | 60 list reads + per-PR detail reads | compare/files on change | not measured; no workflow in repo |
| 2 | skills | 60 | few | not measured; no workflow |
| 3 | dotfiles | 60 | few | not measured; no workflow |
| 4 | form-engine | 60 | few | not measured; no workflow |
| 5 | we_go_next_dev (parked, still ticks) | 60 | few | not measured; `ci.yml` heavy per run, on every PR push and main |
| 6 | ui-o-matic | 60 if listed | few | not measured; `check.yml` runs on `push` and `pull_request`, so PR branches build twice |
| 7 | foreman (old) | 60 | few | not measured; no workflow |

Order within the GraphQL tier is a hypothesis (open-PR counts not read). gw2 and wow-addons have no GitHub remote in `projects.toml`.

## Proposed tickets (not filed)

Full text, with evidence, is in the note.

1. **Record why GitHub refused a read.** For you: the next refusal is explained from a log line (exact message, `retry-after`, `rate_limit` snapshot) instead of guessed. How to check: force a refusal in a test double; the line appears; throttle tests stay green. Evidence: the unknown cause above.
2. **Stop ticking pull lists for repos nobody is looking at.** For you: parked repos and repos with the pulls screen closed stop reading every minute. How to check: parked repo, pulls screen closed, no `gh pr list` for 10 minutes; opening the screen reads at once. Evidence: `fetch_pulls` ticks every repo (`pulls.rs:450-460`).
3. **Make the pull list read cheaper.** For you: fetch check rollups and file lists only for PRs whose head changed. How to check: points per read (`rate_limit` before/after) drop with one open PR; rows unchanged. Evidence: `forge.rs:172` fields, 1,000 limit.
4. **Share one reader across windows.** For you: a second window reuses the first's recent read. How to check: two windows, calls/hour equal one window's. Evidence: per-process `Cache`/`RateLimit`. Decide after 1–3 show whether it is needed.
5. **Stop double CI runs in ui-o-matic.** For you: one run per push to a PR branch. How to check: push to a PR branch makes one run. Evidence: `check.yml` `on:`. Changes a workflow outside docket; needs the owner's approval.
6. **Take the measured baseline with a logged-in `gh`.** For you: replaces every "not measured" cell: `rate_limit` before/after a minute of idle windows, and `actions/runs` totals (last 30 days) for we_go_next_dev and ui-o-matic. How to check: numbers added to the note.

## Review notes

- **Standards:** no code, workflow or config changed; the note is the only file. No work_mac or work project names.
- **Spec:** the note names every registered project, ranks them, lists heavy mechanisms and gives the refusal hypothesis. **Unmet:** measured GraphQL/REST per hour and Actions runs/minutes (no GitHub access). Marked "not measured" throughout.
- **Risk:** none (docs only).
- Unverified: window count and open-PR counts on 2026-12-25; per-query point cost; remote workflow state (local checkouts only); the farview example and `issue_chat.rs` `gh` uses were only grepped.
- A tracker detail: the owner's `projects.toml` has no "pinned" field, so "unpinned" was read as everything except docket (baseline).

## Gates

Final gate in terminal t82g: see the line at the bottom of this report.

Gate command: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-zoc --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
Result: `gates docs/docket-zoc-github-audit: ok` at HEAD ed9f98c1 (terminal t82g, exit 0). Test sessions: none started.
