# docket-cuj report (r2)

## Fix
The menu opened from "Projects · N running" now keeps place numbers, order arrows and the type button, in saved order. In `crates/docket-window/src/view/picker.rs`:
- `Menu.tag_running` is replaced by `Menu.running`, the hidden running projects, used only for the "N running" label.
- `open_running_picker` no longer puts them in `first`. `first` stays empty, so the menu is the saved-order list with controls.
- Panel width is 660 px when `running` is non-empty (560 plain, 382 for "+N more need you", which is unchanged).
- `open_running_picker` and `open_picker` became `pub(crate)` so the tests can open each list.

## Tests (all pass)
- `topbar::running_hidden::the_list_keeps_saved_order_with_hidden_running_projects_tagged_in_place`
- `…::the_running_list_has_places_arrows_and_type_buttons_for_every_unparked_project` (places, arrows, Park and Pin for all five; the running label is left of the arrows; Move up renumbers 3 → 2 and the label follows)
- `…::the_running_list_is_wide_enough_for_the_project_name` (1198 and 658)
- `…::projects_without_a_tab_because_they_are_unranked_count_too` (updated)
- `projects::project_type::the_list_from_the_running_button_keeps_type_buttons_and_arrows` (type button)
- `projects::project_type::the_more_need_you_list_keeps_its_short_form`
- The footer and button count tests (`hidden_running_builds_count_on_the_projects_button` and the rest) pass unchanged. The count code was not touched.

## Captures (`~/dev/utils/docket/builds/docket-cuj/evidence/`, manifest.json written)
- `docket-cuj/menu-1198`: before-menu-1198.png, after-menu-1198.png (dark)
- `docket-cuj/menu-658`: before-menu-658.png, after-menu-658.png (light)

"Before" is a build of `origin/main` in `/var/tmp/docket-cuj-menu-arrows/before`, using the same capture test and made-up data. The capture test is `running_menu_capture`, gated by `DOCKET_CUJ_OUT` and `DOCKET_CUJ_NAME`.

## Gates
- `cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-cuj --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` passed at HEAD 71380187 (`gates fix/docket-cuj-menu-arrows: ok`). The first run failed clippy on a cast in my capture test; fixed.

Commits: 86faa0bf, 04627ec8, 71380187.

## Review notes
- Standards: no new abstraction, with a field swap and a width match. Clippy and fmt are clean.
- Spec: every item on the checklist is covered by a test, apart from the points below. The count on the button, the "N running" labels, the "+N more need you" list and the build ranker are untouched.
- Risk: no persistence or wire change. Moving a project writes through the existing path.
- Unverified or open:
  - The long made-up name "form-bench-performance" is still truncated with "…" at about 15 letters in both captures. This matches the picked mockup. Wider than 660 would crowd the controls at 658.
  - "Unknown type" in the captures comes from the fixture having no project types. It isn't a regression.
  - I did not use `ux-critique` beyond reading the captures myself.
  - The after-menu-1198 and after-menu-658 captures look as expected: aligned columns, disabled first-up and last-down arrows.
  - The parked-project group was not re-tested for this build. Its code is unchanged.
