## Summary

Each project row in the window's picker gets a type button beside Park. Opening it lists the factory table's types (Production first) with their plain-words rules. Choosing one writes this machine's `projects.local.toml`. `docket project-type TYPE --owner` makes the same change.

```text
picker row:  [place] name  [↑][↓]  [Type ▾]  [Park]  [Pin]
                                      │
   Toggle ─► panel: radio per factory type + "Protected paths and one-way changes always need your Approve."
                │ pick a type that needs no Approve, from Production / no type / unknown
                ▼
             confirm: "Change atlas to Personal?  Agents can then merge atlas pull requests
                       without your Approve. A pull request will need <rule>."  [Cancel] [Change to Personal]
                │ any other pick (stricter, sideways, or a type that still needs Approve) writes at once
                ▼
             docket_core::project_type::set  ─►  projects.local.toml (toml_edit; only that entry's `type` changes)
                ▼
             pulls re-evaluated (Manual refresh); `docket pull show` reads the file each run, so no restart

crates/docket-core/src/
├── config/type_setting.rs   # Current (Unset | Set | Unreadable | Unregistered), types(), current(), set()
├── pull/merge_types.rs      # factory_types(): the table as MergeType {key, name, owner_approve, rule, needs}
└── project_type.rs          # public facade
crates/docket-cli/src/write.rs        # `project-type TYPE --owner`
crates/docket-window/src/view/picker/project_type.rs   # control, `docket_fsm::machine!` Closed/Choosing/Confirming/Saving
```

Tickets: docket-p9m.26
Design: docket-p9m.26 docket-q-5c93c124f77c4d73 e9812b845e5ab4562bf7cb8939baf21de8bcc8a85fd34d63e439aa77e94f88d6 Type button beside Park (mockup)
Visual change: docket-p9m.26/current-1198-dark: type button on every picker row (no type shows Production, unknown shows a warning), picker 452 → 560 px wide
Visual change: docket-p9m.26/current-658-light: the same at 658 px, light
Visual change: docket-p9m.26/choices-1198-dark: panel with each factory type and its rule
Visual change: docket-p9m.26/choices-658-light: the same at 658 px, light
Visual change: docket-p9m.26/confirm-1198-dark: confirmation before a switch away from Production
Visual change: docket-p9m.26/confirm-658-light: the same at 658 px, light
Visual change: docket-p9m.26/unknown-1198-dark: unknown type as a warning, no choice selected
Visual change: docket-p9m.26/unknown-658-light: the same at 658 px, light

## Try it

The window is a native app, so there is no preview server or walkthrough (the brief set browser checks to None). To try it without touching your real settings, give the built binary a scratch config:

```sh
mkdir -p /tmp/try/docket && cd /tmp/try
printf "repos = ['$HOME/dev/utils/docket']\n" > docket/config.toml
printf "[[repos]]\nkey = 'docket'\npath = '$HOME/dev/utils/docket'\ntype = 'staging'\n" > docket/projects.toml
XDG_CONFIG_HOME=/tmp/try ~/dev/utils/docket-worktrees/docket-p9m.26-project-type/target/debug/docket ui
```

Open **Projects**. You should see docket's button read **Unknown type** in the warning colour. Open it: Production, Personal and Prototyping each show their rule and none is selected. Pick Personal: a confirmation says agents can then merge without your Approve; Cancel writes nothing, **Change to Personal** writes `/tmp/try/docket/projects.local.toml`. The skills factory table is only found when a skills checkout whose origin is `rpmessner/skills` is in that config's `repos`; without it only Production is offered.
From a terminal: `docket project-type personal --owner` (refused without `--owner`).

## Evidence

- **Before:** `~/dev/utils/docket/builds/docket-p9m.26/evidence/before/*.png` (cached `origin/main`, picker with no type button).
  **After:** `~/dev/utils/docket/builds/docket-p9m.26/evidence/after/*.png` (this branch).
  Real native window (`docket ui shot`) in a private headless Sway, made-up repos (atlas none, ember unknown `staging`, harbor personal, lantern prototyping, plus a skills checkout with the factory table) in a scratch config; the dark palette is the owner's Forest Night, the light one Catppuccin Latte; tight crops of the picker. Every "before" state is the one picker today, since the old picker has nothing to open. The skills checkout also lists as a fifth row, `skills !` (not a docket project). Clicks came from a virtual pointer; I also confirmed the write end to end: choosing Personal for atlas in the window put `[[repos]] key = "atlas" type = "personal"` in the scratch `projects.local.toml` and the button read Personal.
- **Tests (new):** `config::type_setting::tests` (8: local entry shown and replaced, shared file byte for byte, trailing comment kept, unlisted/unreadable/symlinked refused, same-type writes nothing); `merge_types::tests` factory table (2); window `input_tests::projects::project_type` (10) and the control's machine (2); CLI `the_owner_command_changes_the_rule_the_next_verdict_uses_and_agents_cannot` (production → prototyping flips `docket pull show` to `type_prototyping` and `review-routing` with no restart; no `--owner` refused and the file is untouched; unknown type refused); `guard paths` lists `project-type` as an owner command.
- **Gates:** `verify-merge` unit tests (4 ok) and `verify-merge.py`: exit 0, 441 file sets, 137 command checks, 0 discrepancies. Final gate at `7b86204a07286d74468f36485d98d56cffd95a94`: `gates feat/docket-p9m.26-project-type: ok`.

Captured: d410f7c37eef79757698c2b721cc548ee17edde9 7b86204a07286d74468f36485d98d56cffd95a94



## Merge Danger

**Door:** two-way

**Blast Radius:** project-settings

A wrong switch from Production lets agents merge that project's pull requests without Approve. Every switch away from Production or an unknown type needs the owner's confirmation in the window; from a terminal it needs `--owner`, which the agent guard already treats as owner-only. Protected paths and one-way changes still need Approve on every type. The change touches no project's current type.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
