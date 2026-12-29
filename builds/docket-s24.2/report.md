# docket-s24.2 report

HEAD `5deee8c0` (commits 92c7e5c3, 066fdd87, 5deee8c0). Final gate passed at this HEAD:
`cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-s24.2 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-s24.2-idle-reads: ok`.

## New schedule (`pulls.rs` `fetch_pulls`/`pulls_wanted`, `pulls/refresh.rs`)
- **Parked repo**: never read by Startup or Tick. `Feed::settled` counts a parked repo as settled, so slot input, wake and alert code that waits for a first listing does not hang. Opening it (Enter/Switch/Activate/Manual) still reads at once.
- **Repo that something needs fresh**: 60 s `Tick`, as before. That is the selected repo, the repo whose pulls screen is showing (and every repo when the combined queue or the desk Pull-request filter is open), a repo with a go-ready ticket, a repo with a live build, a repo with a waiting advisory/closed/sent-back notice (`Receipts::awaits_pulls`), and a repo with an approved PR not yet seen merged (`Feed::merge_pending`).
- **Everything else**: new `Trigger::Idle`, `IDLE_PERIOD` = 5 min. Error backoff still applies (max of backoff and 5 min).
- Opening the screen reads at once (existing `Enter` trigger, zero wait); a repo becoming needed (go-ready, build starts) is read on the next 1 s tick, since its last read is already over a minute old.

## Visible lag (for the PR; coordinator approved option A)
The pull-request count badge on the dashboard / project picker for an **unselected repo with nothing waiting on it** can be up to **5 minutes** old (was 1 minute). The selected repo's badge stays at 1 minute. The stalled list for such a repo uses the same listing, but a repo with a live build is kept at 60 s.

## Readers of the cached listing
| Reader | Needs | Handled |
|---|---|---|
| Go pickup (`pickup.rs` `branch_pull`, `read_failed`, `pulls_checked`) | fresh | repo with go-ready ticket stays 60 s |
| Slot reviews / collision rosters (`go/slots.rs`) | fresh for go-ready repos; settled for all | same; parked counts settled |
| Wake: advisory/closed/sent-back (`wake/deferred.rs`) | fresh | repo with a waiting row stays 60 s |
| Wake: merge detection (`confirmed_merge`, `previous()`) | fresh | repo with approved unmerged PR stays 60 s |
| Stalled list / `work_evidence` | fresh while a build is live | live-build repo stays 60 s |
| Approve button, merge guard | read at press/Approved trigger (unchanged) | `Approved`/`Manual` bypass the schedule |
| Picker/scope/dashboard badges (`pull_count`) | recent enough | up to 5 min off-screen (accepted) |
| Needs-you ledger, pulls screen, board reviews | on screen | on-screen repo is fresh |

## Call counts (stub `gh` logging `pr list`, simulated clock, 600 s, two repos, one window, pulls screen closed)
- Before (60 s tick for every repo, parked included): alpha 11, beta 11 → 22 (derived from the old `PERIOD`; the old tick was unconditional).
- After, alpha selected, beta unselected idle: alpha 11, beta 3 → 14.
- After, alpha parked: alpha 0, beta 3 (beta unselected) → 3.
Test: `the_repo_on_screen_reads_every_minute_and_an_off_screen_one_every_five`, `a_parked_repo_is_never_listed_in_the_background`. The counts come from the window's own tick with the stub, not a live multi-minute run.

## Tests (`input_tests/idle_reads.rs`, `input_tests.rs`)
- `a_parked_repo_is_never_listed_in_the_background`
- `the_repo_on_screen_reads_every_minute_and_an_off_screen_one_every_five`
- `opening_the_pull_requests_screen_reads_the_repo_at_once`
- `go_pickup_reads_in_review_for_an_open_pull_in_a_repo_whose_screen_is_closed` (go-ready ticket, PR opens while closed, read within a minute, pickup = WaitingOnYou)
- Changed: `pulls_badges_refresh_on_dashboard_at_start_focus_and_one_minute` now expects the unselected repo's badge at 5 min.

## Review notes
- Standards: no new abstraction beyond one trigger and one predicate; `fetch_pulls` and `Trigger` widened to `pub(super)` for tests only. No change to fields read, `throttle.rs`, `forge.rs` (s24.1/s24.3 clear).
- Spec: parked, off-screen, immediate-on-open and reader correctness covered by the tests above.
- Risk: `ready_go_with_live` ignores Go-marked tickets blocked by dependencies; those do not need a pickup read until they become ready, and the next tick after that reads. Other repos' notices that are not advisory/closed/sent-back never needed pull data.
- Unverified: no live multi-minute run against real GitHub; the "before" count is derived from the old constant, not measured with a before-build.
- Not done / out of scope: sharing one reader across windows.
