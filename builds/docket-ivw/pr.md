## Summary

Tickets: docket-ivw
Design: None: nothing a user sees changes.

docket-g33 found that a `try_lock` on a docket lock file can fail with WouldBlock even when no other writer holds the lock. flock belongs to the open file description, so a concurrent fork in the same process briefly holds a copy of the lock descriptor until it execs. Four more lock sites had the same pattern. They now use g33's bounded wait, so each lock is shared and stays in one place.

```diff
 capacity::lock_within(file, LOCK_WAIT)     retry try_lock every 5ms for up to 2s; then WouldBlock
   edit_config                                (already, from docket-g33)
+  onboarding::update                         repo requests file
+  pull::sent_back::Attempt::publish          per-head send-back delivery
+  pull::receipt::Store::publish_locked       saved approval
+  pull::receipt::Store::publish_paired_locked  signed approval
 repository::blockers::read                 unchanged: try_lock_shared, never waits (see below)
```

`blockers::read` is a foreign read whose comment says it never waits for another writer, so it keeps refusing at once. A follow-up in Backlog covers the rare spurious failure there.

## Evidence

The mechanism probe ran outside the repo. One thread spawned `true` about 3000 times while another looped open, lock and drop on a lock file. No other process held the lock.

| Mode | Runs | WouldBlock |
| --- | --- | --- |
| `try_lock` | 3 | 131,719 / 169,965 / 139,857 (about 12% of attempts) |
| `lock_within` (2s) | 3 | 0 / 0 / 0 |

Site suites under CPU load (8 busy loops, 20 runs each): docket-core `receipt` 0/20, `signed_approval` 0/20, docket-cli `onboarding` 0/20, `pull` 0/20. No before run was taken at the site level: the existing site tests don't hit the fork window on their own. The before/after comparison comes from the probe, which exercises the same primitive.

- `lock_within_refuses_a_lock_held_past_the_bound`: a lock held through the call still returns WouldBlock.
- `lock_within_takes_a_lock_released_during_the_wait`: a lock released mid-wait is taken.
- The full gate is recorded with closeout at fd9741f9.

## Merge Danger

**Door:** two-way

**Blast Radius:** lock waits

Adding a repo request, saving an approval and delivering a send-back used to fail at once when another writer held the lock. Now they wait up to 2 seconds first, then fail the same way. A second send-back publish during a slow delivery waits up to 2 seconds before refusing. Lock file paths and formats are unchanged. Not checked on macOS, where flock behaves differently.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
