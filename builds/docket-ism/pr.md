## Summary

When a project with running builds has no visible tab, the Projects button says so: `Projects · N running`. Opening it lists those projects first, each tagged `N running`. This is the owner's pick B.

```diff
 top bar (crates/docket-window/src/view/picker/shortcuts.rs)
   [Local] [machines] [+] [⇆]   [All projects] [tabs that fit…] [+N more need you]
-  [Projects ▾]
+  [Projects · N running ▾]   # N = running builds in projects with no visible tab
```

Tickets: docket-ism
Design: docket-ism docket-q-6ca9251626e3d724 e267cb7deed2f985f07c2af8d8d06d712333fc159d1ed2db8ed9399d9c06b292 B: count on the Projects button (mockup)
Visual change: docket-ism/topbar-1087: the Projects button reads "Projects · 5 running" when a hidden project has 5 builds running
Visual change: docket-ism/topbar-658-light: the same on the narrow, wrapped bar, where the longer label costs one tab

- **What N counts:** builds in projects with no visible tab. That covers tabs dropped because the window is too narrow, and projects that never get a tab: more than five, not pinned, nothing waiting. The open project's builds never count.
- **Room for the label:** `fit_tabs` reserves room for the longer label. When even the open tab alone leaves no room, the button stays `Projects` rather than running off the bar.
- **Where N comes from:** the existing per-project count, `Limits::capacity(prefix, …).repo_running`.
- **Unchanged:** `+N more need you`, the footer count, pinned order, waiting counts and the slot limit menu.

## Try it

Pin five projects, have builds running in one whose tab is hidden, and narrow the window until that tab drops. The Projects button reads `Projects · N running`. Click it: that project is first, tagged `N running`.

## Evidence

- New tests in `input_tests/topbar/running_hidden.rs`:
  - Red before the change, green after:
    - `hidden_running_builds_count_on_the_projects_button`
    - `the_count_follows_the_builds_as_they_finish`
    - `the_label_reserves_room_so_the_button_never_leaves_the_window` (sweeps 900–1300 px)
    - `the_list_puts_hidden_running_projects_first_each_tagged`
    - `projects_without_a_tab_because_they_are_unranked_count_too`
  - Guards that passed before and after:
    - `no_running_builds_in_hidden_projects_leaves_the_button_alone`
    - `the_plain_button_opens_the_list_untagged`
- `cargo test -p docket-window`: 1182 passed. The workspace gate passes at `015cf529`.
- The pictures use made-up projects and builds, rendered offscreen. The extra picture shows the opened list with the hidden running project first.

Captured: 1ddeb1aef53dee3229d2f3847e94a7e44c4fde18 015cf529e0feef4f422e12f3394f0911b26b1a0f

## Merge Danger

**Door:** two-way

Window-only. No data, wire or settings change.

**Blast Radius:** top-bar

The longer label can push one more tab behind `+N more need you` at narrow widths.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
