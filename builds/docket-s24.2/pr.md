## Summary

The window stops listing pull requests every minute for repos nobody is looking at. Parked repos are not listed in the background at all, and repos with nothing waiting on them are listed every 5 minutes instead of every minute.

```diff
 every 1 s tick, for each repo
-  list pull requests if the last read is over 60 s old
+  parked                                         -> skip
+  selected, on screen, go-ready ticket, live build,
+  waiting notice, or approved PR not seen merged  -> every 60 s
+  anything else                                   -> every 5 min
 opening a repo or its Pull requests screen        -> read at once
 Approve, manual refresh                           -> read at once
```

Everything that needs fresh pull request facts keeps its 60-second reads: Go pickup, slot rosters, the wake notices (advisory, closed, sent back), merge detection, and the stalled list while a build runs. Parked repos count as settled, so nothing waits forever on their first listing.

**One visible change:** the pull request count on the dashboard and project picker for a repo that isn't selected and has nothing waiting can be up to 5 minutes old (it was 1 minute). The selected repo's count stays at 1 minute.

Tickets: docket-s24.2

## Evidence

Simulated clock and a stub `gh` that logs `pr list`, one window, Pull requests screen closed, 10 minutes, two repos:

| Case | List reads |
| --- | --- |
| Before (every repo every minute) | 22 |
| After, one selected, one idle | 14 |
| After, one parked, one idle | 3 |

The "before" count follows from the old 60-second period; it was not run on the old build.

Tests (`input_tests/idle_reads.rs`):
- `a_parked_repo_is_never_listed_in_the_background`
- `the_repo_on_screen_reads_every_minute_and_an_off_screen_one_every_five`
- `opening_the_pull_requests_screen_reads_the_repo_at_once`
- `go_pickup_reads_in_review_for_an_open_pull_in_a_repo_whose_screen_is_closed`
- Changed: `pulls_badges_refresh_on_dashboard_at_start_focus_and_one_minute` expects the unselected repo's count at 5 minutes.

Not run against live GitHub for several minutes.

Nothing to try by hand beyond the 5-minute count above: the other changes are fewer background GitHub calls.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-refresh

If a reader needed fresher data than listed, a pickup or notice could come up to 5 minutes late for an idle repo. The readers that need it are kept at 60 seconds and tested.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
