## Summary

A project that follows settings chooses what needs your Go. No project follows settings until docket-n0r.10, so nothing starts differently today.

| `go` setting | A ticket is ready when |
| --- | --- |
| every ticket | it has its own Go; an approved epic no longer covers its tickets |
| epics (today) | it or an epic above it has Go |
| bugs and chores | as for epics, and a bug or chore that isn't a visual change also starts alone |

```diff
 docket ready / show --json, ticket that started alone
+  "started_by": "settings"          # never "go", no go_from, no approver
 history
+  Started by settings, not by the owner's Go
 <data>/docket/settings/started-alone/<project>/<id>   # guarded; fixes the type once the build starts
```

The owner's Go still wins, including through the remote batch path. Unreadable settings with no last good copy: every ticket needs its Go. In the window a settings start shows like a ticket with no Go; docket-n0r.5 designs how it looks.

Tickets: docket-n0r.4

## Evidence

Nothing to try yet: no project follows settings. On a scratch project under a temporary HOME with `go = bugs_and_chores`, a bug and a chore are ready with `started_by: "settings"` and a task is not.

Tests (`crates/docket-cli/tests/go_settings.rs`, 12 pass):
- `every_ticket_needs_its_own_go_even_under_an_approved_epic`
- `epics_cover_their_tickets_and_nothing_starts_alone`
- `bugs_and_chores_start_alone_unless_visual_and_the_rest_wait`
- `a_ticket_that_started_alone_keeps_the_record_in_json_and_history`
- `the_type_is_fixed_when_the_build_starts`
- `the_owners_go_still_wins_over_a_settings_start`
- `the_owners_go_through_the_remote_batch_path_wins_after_a_settings_start`
- `a_settings_start_is_nobodys_go_in_the_remote_rows`
- `the_started_alone_record_sits_under_a_guarded_settings_path`
- `a_marker_for_a_ticket_settings_never_started_keeps_nothing_going`
- `a_project_without_the_marker_behaves_as_before`
- `without_readable_settings_every_ticket_needs_its_go`

## Merge Danger

**Door:** two-way

**Blast Radius:** go-queue

Affects only projects that follow settings, and none do until docket-n0r.10. The skills' go-state and slot ranker learn `started_by` in sk-04s.7.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
