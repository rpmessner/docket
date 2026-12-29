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

- **Before:** `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-<change>.png` (main at `4fc30a0a`, including the docket-ys4 picker change; picker with no type button), built in a separate worktree outside this one and removed afterwards.
  **After:** `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-<change>.png` (this branch at head `c40d7e59`, which includes publish's merge of `4fc30a0a`). All eight were retaken at that head, same data and crops as before.
  Real native window (`docket ui shot`) in a private headless Sway, made-up repos (atlas none, ember unknown `staging`, harbor personal, lantern prototyping, plus a skills checkout with the factory table) in a scratch config; the dark palette is the owner's Forest Night, the light one Catppuccin Latte; tight crops of the picker. Every "before" is the one picker the base has, since it has nothing to open; it is cropped to its own (narrower) width. The skills checkout also lists as a fifth row (not a docket project, not in `projects.toml`), so it has no type button by design. The orange count badges are the picker's own needs-you counts; the unmodified base `d410f7c3` shows them on the same data, so neither they nor the missing skills button come from the merge (docket-ys4 changed nothing in the picker). I could not reproduce last round's `!` on skills on either build, so it is not in these pictures. Clicks came from a virtual pointer; I also confirmed the write end to end: choosing Personal for atlas in the window put `[[repos]] key = "atlas" type = "personal"` in the scratch `projects.local.toml` and the button read Personal.
- **Tests (new):** `config::type_setting::tests` (8: local entry shown and replaced, shared file byte for byte, trailing comment kept, unlisted/unreadable/symlinked refused, same-type writes nothing); `merge_types::tests` factory table (2); window `input_tests::projects::project_type` (10) and the control's machine (2); CLI `the_owner_command_changes_the_rule_the_next_verdict_uses_and_agents_cannot` (production → prototyping flips `docket pull show` to `type_prototyping` and `review-routing` with no restart; no `--owner` refused and the file is untouched; unknown type refused); `guard paths` lists `project-type` as an owner command.
- **Gates:** `verify-merge` unit tests (4 ok) and `verify-merge.py`: exit 0, 441 file sets, 137 command checks, 0 discrepancies. Final gate passed earlier at `7b86204a`; this round changed no code, so I ran only `cargo test -p docket-window --lib` on the merged head: 1169 passed, 0 failed. Publish runs the full gate.

Captured: 4fc30a0a4fac113f7a7e3be7c8569aacbb979832 c40d7e599577c1c3b62db0e56d171144be780bd5

(Before is `4fc30a0a`, a separate build from a `git worktree add` under `/var/tmp`, removed afterwards.)

| Change | Before | After |
| --- | --- | --- |
| docket-p9m.26/current-1198-dark | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-current-1198-dark.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-current-1198-dark.png` |
| docket-p9m.26/current-658-light | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-current-658-light.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-current-658-light.png` |
| docket-p9m.26/choices-1198-dark | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-choices-1198-dark.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-choices-1198-dark.png` |
| docket-p9m.26/choices-658-light | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-choices-658-light.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-choices-658-light.png` |
| docket-p9m.26/confirm-1198-dark | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-confirm-1198-dark.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-confirm-1198-dark.png` |
| docket-p9m.26/confirm-658-light | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-confirm-658-light.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-confirm-658-light.png` |
| docket-p9m.26/unknown-1198-dark | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-unknown-1198-dark.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-unknown-1198-dark.png` |
| docket-p9m.26/unknown-658-light | `~/dev/utils/docket/builds/docket-p9m.26/evidence/before-unknown-658-light.png` | `~/dev/utils/docket/builds/docket-p9m.26/evidence/after-unknown-658-light.png` |

Manifest: `~/dev/utils/docket/builds/docket-p9m.26/evidence/manifest.json`.

## Merge Danger

**Door:** two-way

**Blast Radius:** project settings. A wrong switch from Production lets agents merge that project's pull requests without Approve. Every switch away from Production or an unknown type needs the owner's confirmation in the window; from a terminal it needs `--owner`, which the agent guard already treats as owner-only. Protected paths and one-way changes still need Approve on every type. The change touches no project's current type.

## Review notes

Commits (base `d410f7c3`): `b3a5b105` core read and write, `cb2103dc` command, `27581adf` picker control, `976785df` Escape test, `162b473a` lints, then two catalog-test fixes ending at `7b86204a`.

**Standards.**
- Fixed: the first gate failed on workspace lints (`Result::ok`, `fs::write`, `from_utf8_lossy`, a 101-line function, a shadowed name); all fixed, clippy clean.
- The mode is a `docket_fsm::machine!` table; a guard is two events (`PickSafe`, `PickLoosening`) because the macro has none. Tests assert only a pick or a confirmation writes, and a confirmation is reached only by a loosening pick.
- I extracted `skills_checkout` out of `load_factory_policy` and `is_project` out of `read_project_merge_settings` (same logic, shared). I did not change how a verdict is computed; the receipt and verify-merge suites pass unchanged.
- Shared with the picker sibling docket-ys4, all in `view/picker.rs`: the `types` field on `Menu`; `open_picker` (reads the types); the `"escape"` arm (closes the panel before the picker); the per-row block in `project_menu` (button, panel, `beneath`); `.w()` 452 → 560 and the list `max_h` 400 → 560 only while a panel is open (the existing twenty-projects test pins the closed height). Also `Model.registry_dir`, and one method in `pulls.rs` (`refresh_after_type_change`).

**Spec.**
- Types come from the factory table (a test adds `staging` and sees it offered); Production is always first; a type docket could not evaluate (bad gate, odd key) is left out.
- No type shows Production and says so; an unknown or unreadable type shows "Unknown type" as a warning with nothing selected and is never a choice.
- The confirmation appears only when the new type needs no Approve and the old one was Production, no type, unknown or unreadable. Back to Production, sideways, or to a type that still needs Approve writes at once. This reads the owner's mockup literally (its open question 1 was Personal ↔ Prototyping; as drawn, no confirmation).
- A local override file's type is the one shown; a change is written to `projects.local.toml`, which wins, so it takes effect. The shared `projects.toml` is never touched.
- Agent shell: the command refuses without `--owner`, and `docket guard paths` already names both settings files and now `project-type` as owner-only. I did not add enforcement beyond the existing guard.

**Risk (persistence, wire formats, concurrency).**
- Writes use `toml_edit` on the local file only, with a compare-and-swap before the rename and the original file mode kept. A symlinked local file and an inline `repos = [...]` array are refused rather than rewritten.
- The window reads the settings and runs `git` for the factory table once when the picker opens, on the UI thread. It stays fast with a handful of projects; it would block briefly on a slow disk.
- The window write is synchronous (like Park); the "saving" state exists in the table but is never visible.
- No wire format or public CLI output changed except the new command's `{"type", "changed"}` JSON.

**Unverified / choices to confirm.**
- Not drawn in the mockup, my call: the type button is absent when a project is not in the owner's project settings (nothing to write) and in the narrow "more" picker (kept at 382 px); a failed write shows a one-line error inside the panel.
- The 658 unknown picture is clipped by the window height like every tall picker; the list scrolls.
- Gates recorded: the one command, `closeout.py gate docket-p9m.26 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`, passing at HEAD `7b86204a07286d74468f36485d98d56cffd95a94` (before the merge round; not rerun by me).
- Process note: the disk quota filled once during the picture builds and blocked every shell command until the owner freed space; nothing was lost.
