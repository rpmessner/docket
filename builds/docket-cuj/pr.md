## Summary

The menu that "Projects · N running" opens has its place numbers, order arrows and type button back, in saved order (option A). Pull request 600 had made it open a shorter list without them whenever a hidden project had builds running.

```diff
 open_running_picker
-  menu.first = hidden running projects    # project_menu then hid places, arrows and type
+  menu.running = hidden running projects  # used only for the "N running" label
+  menu.first stays empty                  # saved-order list with every control
 panel width: 660 px when a running label shows (560 plain, 382 for "+N more need you")
```

The count on the Projects button, the "N running" labels, the shorter "+N more need you" list and how order decides which builds start first are unchanged.

Tickets: docket-cuj
Design: docket-cuj docket-q-b5f8a62a5c493610 e6a802ab94a6e9fba483bf4076d97185d85017facf06183c6d88066c5834046b A: saved order (mockup)
Visual change: docket-cuj/menu-1198: the running menu shows place numbers, arrows and type button in saved order, wider, at 1198 dark
Visual change: docket-cuj/menu-658: the same at 658 light

## Try it

When a project whose tab is hidden has builds running, the top bar reads "Projects · N running". Click it: every project that isn't parked has its place number, arrows and type button, and the running one sits at its saved place with its "N running" label. Move a project up and its number changes.

## Evidence

Made-up projects; "Unknown type" is because the made-up projects have no type set.

Captured: 951833cb86e0ddf191b62247a938570a019fd1c2 71380187be7a0e87a846c5c90a3a2b3e324f0bd6

Tests (`input_tests/topbar/running_hidden.rs`, `input_tests/projects/project_type.rs`):
- `the_list_keeps_saved_order_with_hidden_running_projects_tagged_in_place`
- `the_running_list_has_places_arrows_and_type_buttons_for_every_unparked_project` (Move up renumbers 3 to 2 and the label follows)
- `the_running_list_is_wide_enough_for_the_project_name` (1198 and 658)
- `the_list_from_the_running_button_keeps_type_buttons_and_arrows`
- `the_more_need_you_list_keeps_its_short_form`
- The button and footer count tests pass unchanged.

A very long project name is still shortened with "…" at about 15 letters, as in the picked mockup.

## Merge Danger

**Door:** two-way

**Blast Radius:** projects-menu

🤖 Generated with [Claude Code](https://claude.com/claude-code)
