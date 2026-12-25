# GitHub use by unpinned docket projects (2026-12-25)

Ticket docket-zoc. Read-only audit; nothing was changed.

## Measurement status

**Nothing was measured live.** The build shell has no GitHub login (`gh auth status`: not logged in; no `GH_TOKEN`), so `gh api rate_limit` and `gh api repos/.../actions/runs` could not be called. The audit spent **0 API points**. I did not look for a token elsewhere.

What this note has instead:

- **Read from code**: which calls each caller makes, and how often (`crates/docket-window/src/pulls/*.rs`, `crates/docket-core/src/forge.rs`, dispatch scripts, systemd units, workflow files).
- **Observed by the owner** (ticket docket-zoc, 12:34–12:39 EST): points used rose 1,181 → 1,325 in five minutes, about 29 points/min or about 1,730/hr extrapolated.
- **Estimates** are marked as such. Per-hour numbers below are call counts, not points.

## Which projects

Registered in `~/.config/docket/projects.toml` and `config.toml`. No file marks a project "pinned", so I took "unpinned" as every registered project except docket itself, which is the baseline. A GitHub remote is needed for any call.

| Project | GitHub remote | Parked in window | Workflows |
|---|---|---|---|
| docket (baseline) | rpmessner/docket | no | none in the repo (`.github/` absent at this base) |
| skills | rpmessner/skills | no | none |
| dotfiles | rpmessner/dotfiles | no | none |
| form-engine | rpmessner/form-engine | no | none |
| we_go_next_dev | rpmessner/we_go_next_dev | yes | `ci.yml` |
| ui-o-matic | rpmessner/ui-o-matic | not listed in `config.toml` repos | `check.yml` |
| wow-addons (workspace) | none in `projects.toml` | yes | none |
| gw2 | none in `projects.toml` | yes | none |
| foreman (old) | rpmessner/foreman | no | none |

## GraphQL use: the window pull list

The dominant caller. `fetch_pulls` (`pulls.rs:450`) runs once a second (`poll_pulls`, `pulls.rs:414`) and for **every** repo in the window model whose checkout is readable (`lists_pulls`) asks the cache for a `Trigger::Tick` read; the cache grants one when 60 s (`PERIOD`, `refresh.rs:~74`) have passed since the last start. It is not gated on the Pull requests screen being visible or the repo being focused. Parked repos are skipped only for a manual refresh (`pulls.rs:457`), not for ticks.

Each read is `gh pr list --state open --limit 1000 --json number,title,url,...,statusCheckRollup,body,files,changedFiles` (`forge.rs:172`). That is a GraphQL query, and it carries two nested connections per pull request (check rollup contexts, files). GitHub prices a query as 1 point plus the node requests for connections divided by 100, so cost grows with open pull requests: with none open it is about 1 point; with N open it grows with N, because each PR adds up to 100 check nodes and 100 file nodes (a few points per PR as an upper-bound guess). Not measured.

Per-read extras, per open pull request that changed:

- `carried_head` (`forge.rs`): `repos/.../compare/...` and `git/ref` reads, REST, only when a saved approval's head differs.
- `merge_info::Reader` (`merge_info.rs:134`): `gh pr view --json ...statusCheckRollup` (GraphQL) plus `pulls/N/files` pages (REST) for type-rule checks.
- `ahead` (`forge.rs`): one REST compare, on demand.

Calls per hour (code-derived): **60 list reads per eligible repo per running window**. With the 6 repos that have a GitHub remote and are not skipped (docket, skills, dotfiles, form-engine, we_go_next_dev, foreman) that is up to **360 GraphQL queries/hour per window process**. Every window process has its own `Cache` and its own `RateLimit`, so N windows (and the coordinator/chat windows) multiply this. The number of windows running on 2026-12-25 is **not measured**.

Consistency check: 29 points/min over 360 queries/hr (6 per minute) is about 5 points per query, plausible for repos with one or two open PRs. This fits the code but does not prove which windows or repos did it.

## Other callers

| Caller | Call | Rate | Class | Verdict |
|---|---|---|---|---|
| `recheck.py --all --watch --interval 900` (systemd `dispatch-recheck`, active) | `docket ready --go --json`, `docket coordinator --json` per repo; `go-state.py` runs `gh pr list --head BRANCH --state open --json url` (GraphQL) once per finished build with a report waiting | every 900 s; the `gh` call only for finished builds | GraphQL | Light: at most a few per 15 min. Not measured. |
| `docket pull show` / `docket pull` merge guard (`docket-cli/src/pull.rs:177`) | `gh pr view URL --json fields` (GraphQL), plus files pages (REST), plus a second `pr view` when a type rule needs the post-pagination recheck | per coordinator merge decision | GraphQL + REST | Light; bursts only at merge time. |
| `docket stalled` (`stalled.rs`) | `gh pr view` per pull pin | on demand | GraphQL | Light. |
| `docket-window` farview example, `issue_chat.rs`, `connection/start.rs` | `gh` appears; no polling found | n/a | n/a | Not examined beyond grep. |
| Hooks (`~/.claude/hooks`, dotfiles `claude-hooks`) | `gh pr merge` text is only parsed, never run | n/a | none | No cost. |
| `routine-backup` timer (daily 03:30) | no `gh` use found | daily | none | None. |
| `foreman-*` units | inactive | n/a | n/a | None. |
| Agent sessions (builds, coordinators) | `gh pr view/list/create` by hand | per session | GraphQL | Not measured; shares the same 5,000/hr. |

## Actions: last 30 days

**Not measured** (no GitHub access). Workflow files read:

- **we_go_next_dev `ci.yml`**: triggers `pull_request` (every push to every PR) and `push` to `main`. One `ubuntu-latest` job `quality` with a Postgres service, BEAM, Zig and Codex CLI setup, then Elixir build and tests. Heavy per run (minutes with a cold toolchain); the run count follows PR pushes. The repo is parked in docket, so activity should be low.
- **ui-o-matic `check.yml`**: triggers `push` (every branch, no filter) **and** `pull_request`, so every push to a PR branch runs the job twice. One `ubuntu-latest` job: `apt-get install luajit`, Lua 5.1 and LuaRocks setup, `luarocks install busted luacheck`, `scripts/check.sh`, summary, artifact upload. Probably 2–4 minutes per run, doubled.
- docket, skills, dotfiles, form-engine, foreman, gw2, wow-addons: no `.github/workflows/` in the local checkouts. Local checkout state at this date may differ from GitHub's default branch; not checked remotely.

Actions minutes are not GraphQL or REST quota. They do not explain the GraphQL refusal.

## Ranking

By estimated impact on the shared account's GraphQL allowance (code-derived; no points measured):

| # | Project | GraphQL/hr per window (estimated) | REST | Actions (30 d) |
|---|---|---|---|---|
| 1 | docket (baseline; most open PRs, per-row detail reads) | 60 list reads plus per-PR detail reads | compare/files on change | not measured, no workflow |
| 2 | skills | 60 list reads | few | not measured, no workflow |
| 3 | dotfiles | 60 list reads | few | not measured, no workflow |
| 4 | form-engine | 60 list reads | few | not measured, no workflow |
| 5 | we_go_next_dev (parked, still ticking) | 60 list reads | few | not measured; `ci.yml` heavy per run |
| 6 | ui-o-matic | 60 list reads if registered | few | not measured; `check.yml` doubled |
| 7 | foreman (old) | 60 list reads | few | not measured, no workflow |

Order inside a tier cannot be established without open-PR counts per repo, which I could not read. The ranking above rests on the assumption that docket has the most open PRs; **treat it as a hypothesis**. The heavy item is the mechanism, not any one project: every eligible repo costs the same per-read floor, regardless of whether its pull requests screen is open, and parked repos still tick.

## Why GraphQL refused while `rate_limit` showed points left

**Unknown.** Facts from the code and the owner's observation:

- The message was "API rate limit already exceeded" on a bare `viewer` query while `rate_limit.resources.graphql.remaining` was 3,819 then 3,675.
- `gh` and the window treat that text as the primary limit. In `throttle.rs::observe`, when `rate_limit` shows `remaining > 0`, `graphql_reset` returns `None`, so the window backs off 60→480 s by doubling. Nothing hints at a secondary limit unless the text says "secondary".

Candidates, most likely first:

1. **A secondary (burst) limit**, reported with the primary-limit wording. GraphQL secondary limits count points per minute and concurrent requests; `rate_limit` only reports the hourly primary budget, so it can show points left while a per-minute cap is hit. Fit: every window starts all repos at once (`Trigger::Startup` fan-out, up to 6 queries of up to 1,000 rows with nested connections), and several windows share the account. Against: 29 points/min average is far below the documented per-minute figure, so it needs bursts or a larger multiplier than the average shows. Evidence for the burst is **missing**: the first error time and per-minute spend were not recorded.
2. **A different token or user than the one `rate_limit` reported** (for example `GH_TOKEN` in one window and keyring auth in another). Not checked.
3. **`rate_limit` lagging the live counter.** Possible, not supported by anything here.

To settle it, sample `gh api rate_limit -i` (headers `x-ratelimit-resource`, `retry-after`) the moment a refusal happens, and log the raw stderr. This is proposed in ticket 1 below.

## Proposed tickets (for the coordinator to file; not filed)

1. **Record why GitHub refused a read.** For you: when the window gets a rate-limit refusal it writes the exact GitHub message, `retry-after`, and a `rate_limit` snapshot to one log line, so the next refusal can be explained instead of guessed. How to check: force a refusal in a test double and see the line; the existing throttle tests stay green. Evidence: this audit's "Unknown" above.
2. **Stop ticking pull lists for repos nobody is looking at.** For you: parked repos and repos whose Pull requests screen is closed stop reading every minute, cutting the baseline per window. How to check: with a parked repo and no pulls screen open, a window makes no `gh pr list` call for 10 minutes; opening the screen reads at once. Evidence: `fetch_pulls` ticks every repo; parked is skipped only for manual (`pulls.rs:450-460`).
3. **Make the pull list read cheaper.** For you: the list asks for check rollups and file lists for every open pull request each minute; fetch them only for pull requests whose head changed. How to check: with one open PR, points per read (before/after `rate_limit`) drop; row details unchanged. Evidence: `forge.rs:172` field list, 1,000-row limit.
4. **Share one reader across windows.** For you: several windows share one quota, so a second window should reuse the first's recent read instead of repeating it. How to check: two windows open, calls per hour equal one window's. Evidence: each window has its own `Cache` and `RateLimit`; window count on the day not measured. Larger design change; decide after tickets 1–3 show whether it is needed.
5. **Stop double CI runs in ui-o-matic.** For you: `check.yml` runs on both `push` and `pull_request`, so each pushed PR branch builds twice. How to check: a push to a PR branch makes one run. Evidence: workflow `on:` block. Needs the repo owner's approval since it changes a workflow outside docket.
6. **Take a measured baseline once `gh` is logged in.** For you: this audit could not measure points or Actions minutes; one session with `gh` access records `rate_limit` before and after a minute of idle windows, and `actions/runs` totals for the last 30 days for we_go_next_dev and ui-o-matic. How to check: the numbers replace the "not measured" cells here. Evidence: this note's measurement status.

## Not examined

Window count and open-PR counts per repo on 2026-12-25; coordinator and build sessions' own `gh` calls; Actions history; the farview example; anything on work_mac (out of scope).
