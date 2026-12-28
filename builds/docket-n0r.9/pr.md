## Summary

```text
save settings -> saved here first, then pushed to a private Git repository (on save, reopen or Try again)
  other machine's change, different setting  -> both kept
  same setting                               -> stricter value applies; banner asks which to keep
  offline / push refused                     -> "Saved here only"/"Sync failed" + Try again; nothing lost
merge check for a followed project
  fetch settings once -> on failure use the last good copy (age in `settings sync-status`) -> none: Approve
Settings header: ● Synced | ● Saved here only | ● N settings to decide
Saved here only banner: [Set up the repository] -> panel with the two commands to copy
docket settings connect | sync | sync-status | exception …   (changes owner only; exceptions stay on this machine)
```

Tickets: docket-n0r.9
Design: docket-n0r.9 docket-q-9f3783d66dae7568 9f517305f8e45737202f52383086d45a6ff6b5dd582d51549eba08b16d0294a1 A: status in the header, question in a banner (mockup)
Visual change: docket-n0r.9/synced-1600: green Synced beside History
Visual change: docket-n0r.9/here-only-1600: amber "Settings stay on this machine" banner with Set up the repository
Visual change: docket-n0r.9/disagree-1600: orange banner asking which machine's value to keep
Visual change: docket-n0r.9/here-only-800: the offline banner with Try again, narrow dark window
Visual change: docket-n0r.9/disagree-800: both Keep pairs fit in the narrow dark window

Settings follow the owner to every machine through a private repository they create. Nothing switches over by itself: until the owner connects a repository, settings stay on the machine they were saved on.

## Try it

Install, open a project's settings: the header says "Saved here only" and the amber banner offers Set up the repository. Click it: the panel shows the two commands with Copy buttons; Esc returns. To really sync, create an empty **private** repository and on each machine run, from a shared project's checkout, with a different label per machine:

```sh
docket settings connect '<ssh url>' '<label>' --owner
docket settings sync --owner
```

## Evidence

- **Before:** settings lived on one machine only; the merge check read local settings.
- **After:** two-machine tests through real bare repositories: `another_machine_receives_a_saved_setting`, `concurrent_saves_to_different_settings_reach_both_machines`, `a_concurrent_change_cannot_replace_the_stricter_value`, `offline_save_is_still_saved_and_reaches_the_other_machine_on_retry`, `racing_fast_forward_pushes_leave_both_changes_recoverable`, `merge_without_approve_fetches_stricter_settings_then_uses_the_last_good_copy_offline`, `local_project_never_gets_a_remote_branch`, `every_command_that_changes_settings_is_owner_only_except_the_rule_copy`; window `repository_setup_copies_commands_and_escape_returns_to_settings` and `warning_banners_keep_warm_distinct_fills_and_readable_ink` (4.5:1 contrast). Guard probes through Claude, Pi and agy refuse agent writes. Native clicks: Keep answers only its own question; Try again delivers an offline save. Captures from the real window with made-up machines `studio` and `laptop`; they keep the shipped settings layout and match option A's banners, colours and controls. `scripts/gate.sh` passed at the pinned head. No hosted repository was created or tested.

Captured: 30602ff23f8e89db94595f1f3fdb112a87aba8cb c389798ff173d730b2d44148ca9b27d0625193cf

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Saves always land locally first; a refused push loses nothing, and a race keeps both changes. The merge check gains one fetch and falls back to the last good copy, then to Approve. The owner connects a repository by hand; until then nothing syncs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
