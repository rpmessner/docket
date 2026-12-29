## Summary

You can change a project's settings from the command line: see them, change them, preview what a change does, save it with a reason, and go back to an earlier version. No project follows these settings yet: every project behaves as today.

```text
docket settings show                         what applies, and what differs from the template
docket settings change approve=risky --owner unsaved edits
docket settings preview --owner              stricter (starts now) / looser (only later builds)
docket settings save --why "…" --owner       writes exactly what the last preview showed
docket settings restore <n> --owner          an earlier version, saved as a new one
docket settings history                      who, when, why
docket settings rule-copy <ticket>           the rules a build starts with, saved once
```

- Saving, changing, discarding and restoring are owner-only commands, so the guards refuse agents. `rule-copy` is the spec's exception (docket saves it at build start).
- Stored as JSON with a format version from the start. Each save is a new numbered version; two saves at once can't both win, and the loser gets a fresh preview.
- If settings can't be read, docket uses the last good copy and says how old it is; with no copy, everything needs your Approve.
- Everything lives under docket's data and config folders, which the dotfiles guard protects: `docket guard paths --json` gains a `settings` key listing them.

Tickets: docket-n0r.2

## Try it

In a registered project's checkout (for example docket):

```
docket settings show
docket settings change approve=risky --owner
docket settings preview --owner
docket settings discard --owner
```

You should see the production template's settings, then a preview listing approve "always → risky" under "Looser: only for builds that start later", with a note that no project follows these settings yet. `discard` drops the edit without saving. Without `--owner`, `change` is refused. If you save instead, the version stays in history; nothing changes how the project builds or merges.

## Evidence

The ticket's five checks, with their tests:
1. A save writes exactly what the last preview showed; nothing saves while settings can't be read; edits end only by discard or save (`a_save_writes_exactly_what_the_last_preview_showed`, `nothing_saves_or_changes_while_settings_cannot_be_read`, `edits_end_only_by_discard_or_save`, CLI `a_save_after_another_machine_saved_exits_1_with_a_new_preview_and_writes_nothing`).
2. The preview splits stricter from looser (`preview_splits_by_direction`, `going_back_is_the_opposite_direction`, `a_mixed_checklist_change_names_each_side`).
3. A change with no obvious direction counts as looser (`a_custom_step_changed_without_an_obvious_direction_counts_as_looser`).
4. Unreadable settings give the last good copy and its age; with no copy everything needs Approve (`unreadable_settings_give_the_last_good_copy_and_its_age`, `with_no_last_good_copy_everything_needs_approve`).
5. A docket update alone changes no project (`a_docket_update_alone_changes_no_project`, `reading_writes_nothing`).

The build ran the How to check in a temporary HOME: three saves, a restore saved as version 3, history with who, when and why, and a rule copy saved once.

The contract keeps version 1: the dotfiles guard already accepts the new `settings` key.

Not built yet (recorded on later tickets): the preview's list of open pull requests (docket-n0r.3), a command to add custom steps (docket-n0r.8), dispatch saving the rule copy at build start (skills).

## Merge Danger

**Door:** two-way

The stored format carries version 1; a later change can read or migrate it.

**Blast Radius:** settings

Nothing reads these settings to decide anything yet. The new guard path key is optional for the guard.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
